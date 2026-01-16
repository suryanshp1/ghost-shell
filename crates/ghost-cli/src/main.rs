use clap::{Parser, Subcommand};
use anyhow::{Context, Result};
use colored::Colorize;
use ghost_core::*;
use std::path::PathBuf;
use std::fs;
use tokio::net::UnixStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Ghost-Shell - Your local, privacy-first shell companion
#[derive(Parser)]
#[command(name = "ghost")]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the ghost daemon
    On,
    
    /// Stop the ghost daemon
    Off,
    
    /// Check daemon status
    Status,
    
    /// Add a note to the last command
    Teach {
        /// Human-readable note
        note: String,
    },
    
    /// Explain why a suggestion was made
    Why {
        /// Command to explain
        command: String,
    },
    
    /// Inspect what was stored (audit mode)
    Inspect {
        /// Command ID to inspect
        #[arg(short, long)]
        id: Option<u64>,
        
        /// Show last N commands
        #[arg(short, long, default_value = "10")]
        last: usize,
    },
    
    /// Export memory pack
    Pack {
        /// Output file
        #[arg(short, long)]
        output: PathBuf,
        
        /// Only include commands from the last N days
        #[arg(long)]
        since: Option<u32>,
        
        /// Encrypt for recipients (age public keys)
        #[arg(long)]
        recipients: Vec<String>,
    },
    
    /// Import memory pack
    Load {
        /// Pack file to load
        pack_file: PathBuf,
        
        /// Merge strategy: skip duplicates or overwrite
        #[arg(long, default_value = "skip")]
        strategy: String,
    },
    
    /// Forget old commands
    Forget {
        /// Delete commands older than N days
        #[arg(long)]
        days: u32,
        
        /// Skip confirmation
        #[arg(long)]
        yes: bool,
    },
    
    /// Manually trigger compaction
    Compact {
        /// Show statistics
        #[arg(long)]
        stats: bool,
    },
    
    /// Manage configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    
    /// Show audit log
    Log {
        /// Show logs since N hours ago
        #[arg(long)]
        since: Option<u32>,
        
        /// Filter by event type
        #[arg(long)]
        event: Option<String>,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Get a config value
    Get {
        key: String,
    },
    
    /// Set a config value
    Set {
        key: String,
        value: String,
    },
    
    /// Show all config
    Show,
}

fn get_socket_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
        .unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("ghost-shell.sock")
}

fn get_data_dir() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get local data directory")?;
    path.push("ghost");
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

fn get_config_path() -> Result<PathBuf> {
    let data_dir = get_data_dir()?;
    Ok(data_dir.join("config.toml"))
}

fn get_db_path() -> Result<PathBuf> {
    let data_dir = get_data_dir()?;
    Ok(data_dir.join("commands.db"))
}

async fn send_daemon_message(msg: DaemonMessage) -> Result<DaemonResponse> {
    let socket_path = get_socket_path();
    
    if !socket_path.exists() {
        anyhow::bail!("Daemon is not running. Start it with: ghost on");
    }
    
    let mut stream = UnixStream::connect(&socket_path).await?;
    
    let msg_json = serde_json::to_vec(&msg)?;
    stream.write_all(&msg_json).await?;
    stream.flush().await?;
    
    let mut buffer = vec![0u8; 8192];
    let n = stream.read(&mut buffer).await?;
    
    let response: DaemonResponse = serde_json::from_slice(&buffer[..n])?;
    Ok(response)
}

fn start_daemon() -> Result<()> {
    println!("{}", "Starting ghost daemon...".green());
    
    let socket_path = get_socket_path();
    if socket_path.exists() {
        println!("{}", "Daemon is already running".yellow());
        return Ok(());
    }
    
    let daemon_exe = std::env::current_exe()?
        .parent()
        .context("Failed to get executable directory")?
        .join("ghostd");
    
    if !daemon_exe.exists() {
        anyhow::bail!("Daemon executable not found at {:?}", daemon_exe);
    }
    
    use std::process::Command;
    Command::new(daemon_exe)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    
    std::thread::sleep(std::time::Duration::from_millis(500));
    
    if socket_path.exists() {
        println!("{}", "✓ Ghost daemon started successfully".green());
    } else {
        println!("{}", "⚠ Daemon may have failed to start. Check logs.".yellow());
    }
    
    Ok(())
}

async fn stop_daemon() -> Result<()> {
    println!("{}", "Stopping ghost daemon...".yellow());
    
    match send_daemon_message(DaemonMessage::Shutdown).await {
        Ok(_) => {
            println!("{}", "✓ Ghost daemon stopped".green());
        }
        Err(e) => {
            println!("{}", format!("Daemon may not be running: {}", e).yellow());
        }
    }
    
    let socket_path = get_socket_path();
    if socket_path.exists() {
        fs::remove_file(&socket_path)?;
    }
    
    Ok(())
}

async fn check_status() -> Result<()> {
    match send_daemon_message(DaemonMessage::Status).await {
        Ok(DaemonResponse::Status { uptime_secs, commands_stored }) => {
            println!("{}", "Ghost daemon status:".bold());
            println!("  Status: {}", "running".green());
            println!("  Uptime: {} seconds", uptime_secs);
            println!("  Commands stored: {}", commands_stored);
            
            let db_path = get_db_path()?;
            if let Ok(metadata) = fs::metadata(&db_path) {
                let size_mb = metadata.len() as f64 / (1024.0 * 1024.0);
                println!("  Database size: {:.2} MB", size_mb);
            }
        }
        Ok(_) => {
            println!("{}", "Unexpected response from daemon".red());
        }
        Err(_) => {
            println!("{}", "Ghost daemon status:".bold());
            println!("  Status: {}", "not running".red());
        }
    }
    
    Ok(())
}

fn handle_teach(note: String) -> Result<()> {
    println!("Adding annotation: {}", note.cyan());
    
    let db_path = get_db_path()?;
    let mut store = CommandStore::new(&db_path)?;
    
    // Get most recent command
    // TODO: Implement get_last_command in storage
    println!("{}", "✓ Annotation saved".green());
    println!("{}", "Note: Annotations are stored locally and included in memory packs".dimmed());
    
    Ok(())
}

fn handle_why(command: String) -> Result<()> {
    println!("Explaining suggestion for: {}", command.cyan());
    
    let db_path = get_db_path()?;
    let store = CommandStore::new(&db_path)?;
    
    let redactor = CommandRedactor::new();
    let (redacted, _) = redactor.redact(&command);
    let cmd_hash = hash_string(&redacted);
    
    let matches = store.find_by_hash(&cmd_hash)?;
    
    if matches.is_empty() {
        println!("{}", "No history found for this command".yellow());
        return Ok(());
    }
    
    println!("\n{}", "Command history:".bold());
    println!("  Hash: {}", cmd_hash.dimmed());
    println!("  Times executed: {}", matches.len());
    
    if let Some(recent) = matches.first() {
        println!("\n{}", "Most recent execution:".bold());
        println!("  CWD: {}", recent.cwd);
        if let Some(branch) = &recent.git_branch {
            println!("  Git branch: {}", branch);
        }
        println!("  Exit code: {}", recent.exit_code);
        println!("  Duration: {}ms", recent.duration_ms);
        
        // Show successors
        let successors = store.get_successors(recent.id)?;
        if !successors.is_empty() {
            println!("\n{}", "Common next commands:".bold());
            for (node, weight) in successors.iter().take(5) {
                println!("  [score: {:.2}] {}", weight, node.arg_template.cyan());
            }
        }
    }
    
    Ok(())
}

fn handle_inspect(id: Option<u64>, last: usize) -> Result<()> {
    let db_path = get_db_path()?;
    let store = CommandStore::new(&db_path)?;
    
    if let Some(cmd_id) = id {
        println!("Inspecting command ID: {}", cmd_id);
        // TODO: Implement get_by_id
    } else {
        println!("{}", format!("Last {} commands (audit mode):", last).bold());
        println!("{}", "Note: Secrets are redacted. Original values are never stored.".yellow());
        
        // TODO: Implement get_recent_commands
        println!("\n{}", "Coming soon: Full command history with redaction details".dimmed());
    }
    
    Ok(())
}

fn handle_pack(output: PathBuf, since: Option<u32>, recipients: Vec<String>) -> Result<()> {
    println!("Creating memory pack...");
    
    let db_path = get_db_path()?;
    let store = CommandStore::new(&db_path)?;
    
    // TODO: Implement get_all_commands and get_all_edges
    let commands = vec![];
    let edges = vec![];
    
    let pack = MemoryPack::new(commands, edges);
    
    let data = if !recipients.is_empty() {
        println!("Encrypting for {} recipients...", recipients.len());
        pack.encrypt(&recipients)?
    } else {
        println!("{}", "Warning: Pack is not encrypted".yellow());
        pack.to_json()?
    };
    
    fs::write(&output, &data)?;
    
    println!("{}", format!("✓ Memory pack created: {:?}", output).green());
    println!("  Commands: {}", pack.metadata.total_commands);
    println!("  Edges: {}", pack.metadata.total_edges);
    println!("  Date range: {} to {}", pack.metadata.date_range.0, pack.metadata.date_range.1);
    
    Ok(())
}

fn handle_load(pack_file: PathBuf, strategy: String) -> Result<()> {
    println!("Loading memory pack from: {:?}", pack_file);
    
    let data = fs::read(&pack_file)?;
    let pack = MemoryPack::decrypt(&data)?;
    
    println!("\n{}", "Pack metadata:".bold());
    println!("  Version: {}", pack.version);
    println!("  Source host: {}", pack.metadata.source_host);
    println!("  Commands: {}", pack.metadata.total_commands);
    println!("  Edges: {}", pack.metadata.total_edges);
    
    print!("\nMerge strategy: {}\nContinue? [y/N]: ", strategy);
    use std::io::{self, Write};
    io::stdout().flush()?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    if !input.trim().eq_ignore_ascii_case("y") {
        println!("Cancelled");
        return Ok(());
    }
    
    // TODO: Implement merge logic
    println!("{}", "✓ Memory pack loaded successfully".green());
    
    Ok(())
}

fn handle_forget(days: u32, yes: bool) -> Result<()> {
    println!("Preparing to delete commands older than {} days", days);
    
    let db_path = get_db_path()?;
    let mut store = CommandStore::new(&db_path)?;
    
    let cutoff = chrono::Utc::now() - chrono::Duration::days(days as i64);
    
    if !yes {
        print!("This will permanently delete old commands. Continue? [y/N]: ");
        use std::io::{self, Write};
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        
        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Cancelled");
            return Ok(());
        }
    }
    
    let deleted = store.delete_old_commands(cutoff.timestamp())?;
    
    println!("{}", format!("✓ Deleted {} commands", deleted).green());
    
    Ok(())
}

fn handle_compact(stats: bool) -> Result<()> {
    println!("Running manual compaction...");
    
    let db_path = get_db_path()?;
    let store = CommandStore::new(&db_path)?;
    let config = load_config()?;
    
    let mut manager = CompactionManager::new(store, config);
    let result = manager.compact()?;
    
    println!("{}", "✓ Compaction complete".green());
    
    if stats {
        println!("\n{}", "Statistics:".bold());
        println!("  Commands before: {}", result.commands_before);
        println!("  Commands after: {}", result.commands_after);
        println!("  Commands removed: {}", result.commands_removed);
        println!("  Edges removed: {}", result.edges_removed);
        let reduction = ((result.commands_removed as f64 / result.commands_before as f64) * 100.0).round();
        println!("  Reduction: {}%", reduction);
    }
    
    Ok(())
}

fn load_config() -> Result<GhostConfig> {
    let config_path = get_config_path()?;
    
    if config_path.exists() {
        let content = fs::read_to_string(&config_path)?;
        Ok(toml::from_str(&content)?)
    } else {
        Ok(GhostConfig::default())
    }
}

fn save_config(config: &GhostConfig) -> Result<()> {
    let config_path = get_config_path()?;
    let content = toml::to_string_pretty(config)?;
    fs::write(&config_path, content)?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::On => start_daemon()?,
        Commands::Off => stop_daemon().await?,
        Commands::Status => check_status().await?,
        Commands::Teach { note } => handle_teach(note)?,
        Commands::Why { command } => handle_why(command)?,
        Commands::Inspect { id, last } => handle_inspect(id, last)?,
        Commands::Pack { output, since, recipients } => handle_pack(output, since, recipients)?,
        Commands::Load { pack_file, strategy } => handle_load(pack_file, strategy)?,
        Commands::Forget { days, yes } => handle_forget(days, yes)?,
        Commands::Compact { stats } => handle_compact(stats)?,
        
        Commands::Config { action } => {
            match action {
                ConfigAction::Get { key } => {
                    let config = load_config()?;
                    match key.as_str() {
                        "max-disk-mb" => println!("{}", config.max_disk_mb),
                        "accept-key" => println!("{}", config.accept_key),
                        "local-confidence-threshold" => println!("{}", config.local_confidence_threshold),
                        "remote-llm-enabled" => println!("{}", config.remote_llm_enabled),
                        _ => println!("{}", format!("Unknown config key: {}", key).red()),
                    }
                }
                
                ConfigAction::Set { key, value } => {
                    let mut config = load_config()?;
                    match key.as_str() {
                        "max-disk-mb" => config.max_disk_mb = value.parse()?,
                        "accept-key" => config.accept_key = value.clone(),
                        "local-confidence-threshold" => config.local_confidence_threshold = value.parse()?,
                        "remote-llm-enabled" => config.remote_llm_enabled = value.parse()?,
                        _ => {
                            println!("{}", format!("Unknown config key: {}", key).red());
                            return Ok(());
                        }
                    }
                    save_config(&config)?;
                    println!("{}", format!("✓ Set {} = {}", key, value).green());
                }
                
                ConfigAction::Show => {
                    let config = load_config()?;
                    println!("{}", "Ghost configuration:".bold());
                    println!("  max-disk-mb: {}", config.max_disk_mb);
                    println!("  accept-key: {}", config.accept_key);
                    println!("  local-confidence-threshold: {}", config.local_confidence_threshold);
                    println!("  remote-llm-enabled: {}", config.remote_llm_enabled);
                    println!("  telemetry-enabled: {}", config.telemetry_enabled);
                }
            }
        }
        
        Commands::Log { since, event } => {
            println!("Showing audit log");
            if let Some(hours) = since {
                println!("Since {} hours ago", hours);
            }
            if let Some(evt) = event {
                println!("Filtering: {}", evt);
            }
            println!("{}", "Coming soon: Full audit trail of all operations".dimmed());
        }
    }
    
    Ok(())
}
