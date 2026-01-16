use serde::{Deserialize, Serialize};
use anyhow::Result;

/// Memory pack for export/import
#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryPack {
    pub version: String,
    pub created_at: i64,
    pub commands: Vec<crate::CommandNode>,
    pub edges: Vec<crate::Edge>,
    pub metadata: MemoryPackMetadata,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryPackMetadata {
    pub total_commands: usize,
    pub total_edges: usize,
    pub date_range: (i64, i64),
    pub source_host: String,
}

impl MemoryPack {
    pub fn new(
        commands: Vec<crate::CommandNode>,
        edges: Vec<crate::Edge>,
    ) -> Self {
        let total_commands = commands.len();
        let total_edges = edges.len();
        
        let date_range = if !commands.is_empty() {
            let min = commands.iter().map(|c| c.timestamp).min().unwrap_or(0);
            let max = commands.iter().map(|c| c.timestamp).max().unwrap_or(0);
            (min, max)
        } else {
            (0, 0)
        };
        
        let source_host = hostname::get()
            .ok()
            .and_then(|h| h.into_string().ok())
            .unwrap_or_else(|| "unknown".to_string());
        
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            created_at: chrono::Utc::now().timestamp(),
            commands,
            edges,
            metadata: MemoryPackMetadata {
                total_commands,
                total_edges,
                date_range,
                source_host,
            },
        }
    }
    
    /// Export to JSON
    pub fn to_json(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(self)?)
    }
    
    /// Import from JSON
    pub fn from_json(data: &[u8]) -> Result<Self> {
        Ok(serde_json::from_slice(data)?)
    }
    
    /// Encrypt pack (placeholder for age encryption)
    pub fn encrypt(&self, _recipients: &[String]) -> Result<Vec<u8>> {
        // TODO: Implement age encryption in Q2
        // For now, just return JSON
        self.to_json()
    }
    
    /// Decrypt pack (placeholder for age encryption)
    pub fn decrypt(data: &[u8]) -> Result<Self> {
        // TODO: Implement age decryption in Q2
        // For now, just parse JSON
        Self::from_json(data)
    }
}
