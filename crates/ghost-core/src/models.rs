use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Represents a single command execution in the history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandNode {
    pub id: u64,
    pub cmd_hash: String,
    pub arg_template: String,
    pub cwd: String,
    pub cwd_hash: u64,
    pub git_branch: Option<String>,
    pub k8s_context: Option<String>,
    pub env_sig: u64,
    pub exit_code: i32,
    pub duration_ms: u32,
    pub timestamp: i64,
    pub time_of_day: u8,
    pub user_note: Option<String>,
}

/// Edge in the command graph representing temporal succession
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: u64,
    pub to: u64,
    pub weight: f32,
    pub last_used: i64,
}

/// Current shell session context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub cwd: PathBuf,
    pub git_branch: Option<String>,
    pub k8s_context: Option<String>,
    pub time_of_day: u8,
    pub recent_errors: Vec<i32>,
}

/// A suggested next command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub command: String,
    pub score: f32,
    pub source: SuggestionSource,
    pub context: CommandNode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SuggestionSource {
    Graph,
    Vector,
    Hybrid,
    Remote,
}

/// Configuration for ghost-shell
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostConfig {
    pub max_disk_mb: usize,
    pub accept_key: String,
    pub local_confidence_threshold: f32,
    pub remote_llm_enabled: bool,
    pub remote_endpoint: Option<String>,
    pub telemetry_enabled: bool,
}

impl Default for GhostConfig {
    fn default() -> Self {
        Self {
            max_disk_mb: 500,
            accept_key: "tab".to_string(),
            local_confidence_threshold: 0.6,
            remote_llm_enabled: false,
            remote_endpoint: None,
            telemetry_enabled: false,
        }
    }
}

/// Request from shell hook to daemon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandRequest {
    pub command: String,
    pub exit_code: i32,
    pub duration_ms: u32,
    pub cwd: String,
    pub timestamp: i64,
}

/// Response from daemon to shell hook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub suggestions: Vec<Suggestion>,
    pub max_confidence: f32,
}

/// Daemon control messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DaemonMessage {
    CommandExecuted(CommandRequest),
    GetSuggestions { command: String, context: SessionContext },
    Shutdown,
    Status,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DaemonResponse {
    Ok,
    Suggestions(CommandResponse),
    Status { uptime_secs: u64, commands_stored: u64 },
    Error(String),
}
