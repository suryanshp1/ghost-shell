use ghost_core::*;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use anyhow::Result;
use std::collections::VecDeque;

/// Context extraction utilities
pub struct ContextExtractor;

impl ContextExtractor {
    /// Extract session context from environment
    pub fn extract(cwd: PathBuf) -> SessionContext {
        let git_branch = Self::get_git_branch(&cwd);
        let k8s_context = Self::get_k8s_context();
        let time_of_day = Self::get_time_of_day();
        
        SessionContext {
            cwd,
            git_branch,
            k8s_context,
            time_of_day,
            recent_errors: Vec::new(),
        }
    }
    
    fn get_git_branch(cwd: &PathBuf) -> Option<String> {
        use std::process::Command;
        
        let output = Command::new("git")
            .args(&["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(cwd)
            .output()
            .ok()?;
        
        if output.status.success() {
            String::from_utf8(output.stdout)
                .ok()
                .map(|s| s.trim().to_string())
        } else {
            None
        }
    }
    
    fn get_k8s_context() -> Option<String> {
        use std::process::Command;
        
        let output = Command::new("kubectl")
            .args(&["config", "current-context"])
            .output()
            .ok()?;
        
        if output.status.success() {
            String::from_utf8(output.stdout)
                .ok()
                .map(|s| s.trim().to_string())
        } else {
            None
        }
    }
    
    fn get_time_of_day() -> u8 {
        use chrono::{Local, Timelike};
        Local::now().hour() as u8
    }
}

/// Prediction engine combining graph and context
pub struct PredictionEngine {
    pub store: CommandStore,
    redactor: CommandRedactor,
    last_command_id: Option<u64>,
    recent_failures: VecDeque<i32>,
}

impl PredictionEngine {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let store = CommandStore::new(db_path)?;
        let redactor = CommandRedactor::new();
        
        Ok(Self {
            store,
            redactor,
            last_command_id: None,
            recent_failures: VecDeque::with_capacity(5),
        })
    }
    
    /// Record a command execution
    pub fn record_command(&mut self, req: CommandRequest, context: &SessionContext) -> Result<u64> {
        let (redacted, _secrets) = self.redactor.redact(&req.command);
        let cmd_hash = hash_string(&redacted);
        
        let node = CommandNode {
            id: 0,
            cmd_hash: cmd_hash.clone(),
            arg_template: redacted,
            cwd: req.cwd.clone(),
            cwd_hash: simple_hash(&req.cwd),
            git_branch: context.git_branch.clone(),
            k8s_context: context.k8s_context.clone(),
            env_sig: 0, // TODO: Extract from environment
            exit_code: req.exit_code,
            duration_ms: req.duration_ms,
            timestamp: req.timestamp,
            time_of_day: context.time_of_day,
            user_note: None,
        };
        
        let cmd_id = self.store.insert_command(&node)?;
        
        // Create edge from last command
        if let Some(last_id) = self.last_command_id {
            self.store.upsert_edge(last_id, cmd_id, req.timestamp)?;
        }
        
        // Track failures
        if req.exit_code != 0 {
            self.recent_failures.push_back(req.exit_code);
            if self.recent_failures.len() > 5 {
                self.recent_failures.pop_front();
            }
        }
        
        self.last_command_id = Some(cmd_id);
        Ok(cmd_id)
    }
    
    /// Get suggestions for next command
    pub fn get_suggestions(&self, context: &SessionContext, cmd: &str) -> Result<Vec<Suggestion>> {
        let (redacted, _) = self.redactor.redact(cmd);
        let cmd_hash = hash_string(&redacted);
        
        // Find this command in history
        let matching_commands = self.store.find_by_hash(&cmd_hash)?;
        
        if matching_commands.is_empty() {
            return Ok(Vec::new());
        }
        
        // Get most recent execution
        let recent_command = &matching_commands[0];
        
        // Get successors from graph
        let successors = self.store.get_successors(recent_command.id)?;
        
        // Score and filter
        let mut suggestions: Vec<Suggestion> = successors
            .into_iter()
            .map(|(node, weight)| {
                let mut score = weight;
                
                // Context boosting
                if node.cwd_hash == simple_hash(context.cwd.to_str().unwrap_or("")) {
                    score *= 1.3;
                }
                
                if node.git_branch == context.git_branch && context.git_branch.is_some() {
                    score *= 1.2;
                }
                
                let time_diff = (node.time_of_day as i16 - context.time_of_day as i16).abs();
                if time_diff < 2 {
                    score *= 1.1;
                }
                
                // Age penalty
                let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
                let days_old = (now - node.timestamp) / 86400;
                score *= 0.99_f32.powi(days_old as i32);
                
                Suggestion {
                    command: node.arg_template.clone(),
                    score,
                    source: SuggestionSource::Graph,
                    context: node,
                }
            })
            .collect();
        
        // Sort by score
        suggestions.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        
        // Take top 3
        suggestions.truncate(3);
        
        Ok(suggestions)
    }
    
    /// Check if we should trigger suggestions for a failure
    pub fn should_trigger_for_failure(&self, exit_code: i32, cmd: &str) -> bool {
        // Suppress expected failures
        if exit_code == 1 && (cmd.starts_with("grep") || cmd.starts_with("diff") || cmd.starts_with("test")) {
            return false;
        }
        
        // Suppress intentional fallbacks
        if cmd.contains("|| true") || cmd.contains("|| echo") {
            return false;
        }
        
        // Trigger on serious errors
        if exit_code >= 100 {
            return true;
        }
        
        // Trigger on repeated failures
        self.recent_failures.iter().filter(|&&code| code == exit_code).count() >= 2
    }
    
    /// Update edge weights based on user feedback
    pub fn on_suggestion_accepted(&mut self, from_id: u64, to_id: u64) -> Result<()> {
        self.store.adjust_edge_weight(from_id, to_id, 0.2)
    }
    
    pub fn on_suggestion_rejected(&mut self, from_id: u64, to_id: u64) -> Result<()> {
        self.store.adjust_edge_weight(from_id, to_id, -0.1)
    }
}
