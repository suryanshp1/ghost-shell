use crate::models::*;
use crate::storage::CommandStore;
use crate::hash::*;
use anyhow::Result;
use std::collections::HashMap;
use chrono::{Duration, Utc};

/// Auto-compaction manager
pub struct CompactionManager {
    store: CommandStore,
    config: GhostConfig,
}

impl CompactionManager {
    pub fn new(store: CommandStore, config: GhostConfig) -> Self {
        Self { store, config }
    }
    
    /// Check if compaction is needed
    pub fn needs_compaction(&self) -> Result<bool> {
        let db_size = self.get_db_size()?;
        let max_size = (self.config.max_disk_mb as u64) * 1024 * 1024;
        Ok(db_size > max_size)
    }
    
    /// Get current database size in bytes
    fn get_db_size(&self) -> Result<u64> {
        // In a real implementation, this would check the actual file size
        // For now, estimate based on command count
        let count = self.store.count_commands()?;
        // Rough estimate: 50 bytes per command + 20 bytes per edge
        Ok(count * 70)
    }
    
    /// Run automatic compaction
    pub fn compact(&mut self) -> Result<CompactionStats> {
        let start_count = self.store.count_commands()?;
        
        // Step 1: Prune low-weight edges (< 0.05)
        let edges_removed = self.store.prune_low_weight_edges(0.05)?;
        
        // Step 2: Delete old commands (older than 2 years with no recent edges)
        let two_years_ago = Utc::now() - Duration::days(730);
        let commands_removed = self.store.delete_old_commands(two_years_ago.timestamp())?;
        
        // Step 3: Vacuum database to reclaim space
        // This would run VACUUM on SQLite
        
        let end_count = self.store.count_commands()?;
        
        Ok(CompactionStats {
            commands_before: start_count,
            commands_after: end_count,
            commands_removed: commands_removed as u64,
            edges_removed: edges_removed as u64,
        })
    }
}

#[derive(Debug)]
pub struct CompactionStats {
    pub commands_before: u64,
    pub commands_after: u64,
    pub commands_removed: u64,
    pub edges_removed: u64,
}
