use crate::models::{CommandNode, Edge};
use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::Path;

pub struct CommandStore {
    conn: Connection,
}

impl CommandStore {
    /// Create a new command store from a database path
    pub fn new<P: AsRef<Path>>(db_path: P) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }
    
    /// Initialize database schema
    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS commands (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                cmd_hash TEXT NOT NULL,
                arg_template TEXT NOT NULL,
                cwd TEXT NOT NULL,
                cwd_hash INTEGER NOT NULL,
                git_branch TEXT,
                k8s_context TEXT,
                env_sig INTEGER NOT NULL,
                exit_code INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                time_of_day INTEGER NOT NULL,
                user_note TEXT
            );
            
            CREATE INDEX IF NOT EXISTS idx_cmd_hash ON commands(cmd_hash);
            CREATE INDEX IF NOT EXISTS idx_timestamp ON commands(timestamp);
            CREATE INDEX IF NOT EXISTS idx_cwd_hash ON commands(cwd_hash);
            
            CREATE TABLE IF NOT EXISTS edges (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                from_id INTEGER NOT NULL,
                to_id INTEGER NOT NULL,
                weight REAL NOT NULL DEFAULT 1.0,
                last_used INTEGER NOT NULL,
                FOREIGN KEY(from_id) REFERENCES commands(id),
                FOREIGN KEY(to_id) REFERENCES commands(id),
                UNIQUE(from_id, to_id)
            );
            
            CREATE INDEX IF NOT EXISTS idx_from_id ON edges(from_id);
            CREATE INDEX IF NOT EXISTS idx_to_id ON edges(to_id);
            
            CREATE TABLE IF NOT EXISTS metadata (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            "#
        )?;
        Ok(())
    }
    
    /// Insert a new command node
    pub fn insert_command(&mut self, node: &CommandNode) -> Result<u64> {
        self.conn.execute(
            r#"
            INSERT INTO commands (
                cmd_hash, arg_template, cwd, cwd_hash, git_branch, k8s_context,
                env_sig, exit_code, duration_ms, timestamp, time_of_day, user_note
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            "#,
            params![
                node.cmd_hash,
                node.arg_template,
                node.cwd,
                node.cwd_hash as i64,
                node.git_branch,
                node.k8s_context,
                node.env_sig as i64,
                node.exit_code,
                node.duration_ms,
                node.timestamp,
                node.time_of_day,
                node.user_note,
            ],
        )?;
        
        Ok(self.conn.last_insert_rowid() as u64)
    }
    
    /// Get or create an edge between two commands
    pub fn upsert_edge(&mut self, from_id: u64, to_id: u64, timestamp: i64) -> Result<()> {
        self.conn.execute(
            r#"
            INSERT INTO edges (from_id, to_id, weight, last_used)
            VALUES (?1, ?2, 1.0, ?3)
            ON CONFLICT(from_id, to_id) DO UPDATE SET
                weight = weight + 1.0,
                last_used = ?3
            "#,
            params![from_id as i64, to_id as i64, timestamp],
        )?;
        Ok(())
    }
    
    /// Update edge weight (for learning)
    pub fn adjust_edge_weight(&mut self, from_id: u64, to_id: u64, delta: f32) -> Result<()> {
        self.conn.execute(
            r#"
            UPDATE edges
            SET weight = MAX(0.0, weight + ?3)
            WHERE from_id = ?1 AND to_id = ?2
            "#,
            params![from_id as i64, to_id as i64, delta],
        )?;
        Ok(())
    }
    
    /// Get successors of a command (commands that followed it)
    pub fn get_successors(&self, cmd_id: u64) -> Result<Vec<(CommandNode, f32)>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT c.*, e.weight
            FROM commands c
            JOIN edges e ON c.id = e.to_id
            WHERE e.from_id = ?1
            ORDER BY e.weight DESC
            LIMIT 10
            "#
        )?;
        
        let results = stmt.query_map(params![cmd_id as i64], |row| {
            Ok((
                CommandNode {
                    id: row.get::<_, i64>(0)? as u64,
                    cmd_hash: row.get(1)?,
                    arg_template: row.get(2)?,
                    cwd: row.get(3)?,
                    cwd_hash: row.get::<_, i64>(4)? as u64,
                    git_branch: row.get(5)?,
                    k8s_context: row.get(6)?,
                    env_sig: row.get::<_, i64>(7)? as u64,
                    exit_code: row.get(8)?,
                    duration_ms: row.get(9)?,
                    timestamp: row.get(10)?,
                    time_of_day: row.get(11)?,
                    user_note: row.get(12)?,
                },
                row.get::<_, f32>(13)?,
            ))
        })?;
        
        results.collect::<Result<Vec<_>, _>>().context("Failed to collect successors")
    }
    
    /// Find commands by hash
    pub fn find_by_hash(&self, cmd_hash: &str) -> Result<Vec<CommandNode>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, cmd_hash, arg_template, cwd, cwd_hash, git_branch, k8s_context,
                   env_sig, exit_code, duration_ms, timestamp, time_of_day, user_note
            FROM commands
            WHERE cmd_hash = ?1
            ORDER BY timestamp DESC
            "#
        )?;
        
        let results = stmt.query_map(params![cmd_hash], |row| {
            Ok(CommandNode {
                id: row.get::<_, i64>(0)? as u64,
                cmd_hash: row.get(1)?,
                arg_template: row.get(2)?,
                cwd: row.get(3)?,
                cwd_hash: row.get::<_, i64>(4)? as u64,
                git_branch: row.get(5)?,
                k8s_context: row.get(6)?,
                env_sig: row.get::<_, i64>(7)? as u64,
                exit_code: row.get(8)?,
                duration_ms: row.get(9)?,
                timestamp: row.get(10)?,
                time_of_day: row.get(11)?,
                user_note: row.get(12)?,
            })
        })?;
        
        results.collect::<Result<Vec<_>, _>>().context("Failed to collect commands")
    }
    
    /// Get total number of commands stored
    pub fn count_commands(&self) -> Result<u64> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM commands",
            [],
            |row| row.get(0)
        )?;
        Ok(count as u64)
    }
    
    /// Prune old edges with low weight
    pub fn prune_low_weight_edges(&mut self, min_weight: f32) -> Result<usize> {
        let count = self.conn.execute(
            "DELETE FROM edges WHERE weight < ?1",
            params![min_weight],
        )?;
        Ok(count)
    }
    
    /// Delete commands older than the given timestamp
    pub fn delete_old_commands(&mut self, cutoff_timestamp: i64) -> Result<usize> {
        // First delete edges that reference old commands
        self.conn.execute(
            "DELETE FROM edges WHERE 
             from_id IN (SELECT id FROM commands WHERE timestamp < ?1) OR
             to_id IN (SELECT id FROM commands WHERE timestamp < ?1)",
            params![cutoff_timestamp],
        )?;
        
        // Then delete the old commands
        let deleted = self.conn.execute(
            "DELETE FROM commands WHERE timestamp < ?1",
            params![cutoff_timestamp],
        )?;
        
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_command_storage() -> Result<()> {
        let mut store = CommandStore::new(":memory:")?;
        
        let node = CommandNode {
            id: 0,
            cmd_hash: "test_hash".to_string(),
            arg_template: "ls -la".to_string(),
            cwd: "/tmp".to_string(),
            cwd_hash: 12345,
            git_branch: None,
            k8s_context: None,
            env_sig: 67890,
            exit_code: 0,
            duration_ms: 100,
            timestamp: 1000000,
            time_of_day: 14,
            user_note: None,
        };
        
        let id = store.insert_command(&node)?;
        assert!(id > 0);
        
        let found = store.find_by_hash("test_hash")?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].arg_template, "ls -la");
        
        Ok(())
    }
}
