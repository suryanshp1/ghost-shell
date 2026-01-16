mod prediction;

use ghost_core::*;
use prediction::*;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::net::{UnixListener, UnixStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{info, warn, error};
use std::time::{SystemTime, UNIX_EPOCH};

/// Get the socket path for the daemon
fn get_socket_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
        .unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("ghost-shell.sock")
}

/// Get the data directory for ghost-shell
fn get_data_dir() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get local data directory")?;
    path.push("ghost");
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

/// Ghost daemon state
struct DaemonState {
    engine: PredictionEngine,
    start_time: SystemTime,
}

impl DaemonState {
    fn new() -> Result<Self> {
        let data_dir = get_data_dir()?;
        let db_path = data_dir.join("commands.db");
        
        info!("Initializing database at {:?}", db_path);
        let engine = PredictionEngine::new(db_path)?;
        
        Ok(Self {
            engine,
            start_time: SystemTime::now(),
        })
    }
}

/// Handle a single client connection
async fn handle_client(
    mut stream: UnixStream,
    state: Arc<Mutex<DaemonState>>,
) -> Result<()> {
    let mut buffer = vec![0u8; 8192];
    let n = stream.read(&mut buffer).await?;
    
    if n == 0 {
        return Ok(());
    }
    
    let message: DaemonMessage = serde_json::from_slice(&buffer[..n])?;
    
    let response = match message {
        DaemonMessage::CommandExecuted(req) => {
            let mut state = state.lock().await;
            let context = ContextExtractor::extract(PathBuf::from(&req.cwd));
            
            match state.engine.record_command(req, &context) {
                Ok(_) => DaemonResponse::Ok,
                Err(e) => {
                    error!("Failed to record command: {}", e);
                    DaemonResponse::Error(e.to_string())
                }
            }
        }
        
        DaemonMessage::GetSuggestions { command, context } => {
            let state = state.lock().await;
            
            match state.engine.get_suggestions(&context, &command) {
                Ok(suggestions) => {
                    let max_confidence = suggestions
                        .iter()
                        .map(|s| s.score)
                        .max_by(|a, b| a.partial_cmp(b).unwrap())
                        .unwrap_or(0.0);
                    
                    DaemonResponse::Suggestions(CommandResponse {
                        suggestions,
                        max_confidence,
                    })
                }
                Err(e) => {
                    error!("Failed to get suggestions: {}", e);
                    DaemonResponse::Error(e.to_string())
                }
            }
        }
        
        DaemonMessage::Status => {
            let state = state.lock().await;
            let uptime = state.start_time
                .elapsed()
                .unwrap_or_default()
                .as_secs();
            
            // Get actual command count from database
            let commands_stored = state.engine.store.count_commands().unwrap_or(0);
            
            DaemonResponse::Status {
                uptime_secs: uptime,
                commands_stored,
            }
        }
        
        DaemonMessage::Shutdown => {
            info!("Received shutdown signal");
            return Err(anyhow::anyhow!("Shutdown requested"));
        }
    };
    
    let response_json = serde_json::to_vec(&response)?;
    stream.write_all(&response_json).await?;
    stream.flush().await?;
    
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into())
        )
        .init();
    
    info!("Starting ghost-shell daemon");
    
    // Check if running as root (refuse to start)
    #[cfg(unix)]
    {
        use nix::unistd::Uid;
        if Uid::effective().is_root() {
            error!("Refusing to start as root for security reasons");
            return Err(anyhow::anyhow!("Cannot run as root"));
        }
    }
    
    // Initialize daemon state
    let state = Arc::new(Mutex::new(DaemonState::new()?));
    
    // Set up Unix domain socket
    let socket_path = get_socket_path();
    
    // Remove old socket if it exists
    if socket_path.exists() {
        std::fs::remove_file(&socket_path)?;
    }
    
    let listener = UnixListener::bind(&socket_path)?;
    info!("Listening on {:?}", socket_path);
    
    // Accept connections
    loop {
        match listener.accept().await {
            Ok((stream, _addr)) => {
                let state = Arc::clone(&state);
                tokio::spawn(async move {
                    if let Err(e) = handle_client(stream, state).await {
                        if e.to_string().contains("Shutdown") {
                            info!("Shutting down");
                            std::process::exit(0);
                        }
                        warn!("Error handling client: {}", e);
                    }
                });
            }
            Err(e) => {
                error!("Error accepting connection: {}", e);
            }
        }
    }
}
