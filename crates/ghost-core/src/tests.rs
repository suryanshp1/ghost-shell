#[cfg(test)]
mod integration_tests {
    use ghost_core::*;
    use std::path::PathBuf;
    
    #[test]
    fn test_end_to_end_workflow() {
        // Create in-memory store
        let mut store = CommandStore::new(":memory:").unwrap();
        
        // Simulate user workflow
        let node1 = CommandNode {
            id: 0,
            cmd_hash: hash_string("git status"),
            arg_template: "git status".to_string(),
            cwd: "/tmp/test".to_string(),
            cwd_hash: simple_hash("/tmp/test"),
            git_branch: Some("main".to_string()),
            k8s_context: None,
            env_sig: 0,
            exit_code: 0,
            duration_ms: 50,
            timestamp: 1000000,
            time_of_day: 14,
            user_note: None,
        };
        
        let id1 = store.insert_command(&node1).unwrap();
        
        // Second command that follows first
        let node2 = CommandNode {
            id: 0,
            cmd_hash: hash_string("git add ."),
            arg_template: "git add .".to_string(),
            cwd: "/tmp/test".to_string(),
            cwd_hash: simple_hash("/tmp/test"),
            git_branch: Some("main".to_string()),
            k8s_context: None,
            env_sig: 0,
            exit_code: 0,
            duration_ms: 30,
            timestamp: 1000100,
            time_of_day: 14,
            user_note: None,
        };
        
        let id2 = store.insert_command(&node2).unwrap();
        
        // Create edge
        store.upsert_edge(id1, id2, 1000100).unwrap();
        
        // Test retrieval
        let successors = store.get_successors(id1).unwrap();
        assert_eq!(successors.len(), 1);
        assert_eq!(successors[0].0.arg_template, "git add .");
        assert_eq!(successors[0].1, 1.0); // Initial weight
    }
    
    #[test]
    fn test_learning_feedback() {
        let mut store = CommandStore::new(":memory:").unwrap();
        
        let node1 = CommandNode {
            id: 0,
            cmd_hash: hash_string("ls"),
            arg_template: "ls".to_string(),
            cwd: "/tmp".to_string(),
            cwd_hash: simple_hash("/tmp"),
            git_branch: None,
            k8s_context: None,
            env_sig: 0,
            exit_code: 0,
            duration_ms: 10,
            timestamp: 1000000,
            time_of_day: 10,
            user_note: None,
        };
        
        let id1 = store.insert_command(&node1).unwrap();
        let id2 = store.insert_command(&node1).unwrap();
        
        // Create edge
        store.upsert_edge(id1, id2, 1000000).unwrap();
        
        // User accepts suggestion - increase weight
        store.adjust_edge_weight(id1, id2, 0.2).unwrap();
        
        let successors = store.get_successors(id1).unwrap();
        assert_eq!(successors[0].1, 1.2); // Weight increased
        
        // User rejects - decrease weight
        store.adjust_edge_weight(id1, id2, -0.1).unwrap();
        
        let successors = store.get_successors(id1).unwrap();
        assert_eq!(successors[0].1, 1.1); // Weight decreased
    }
    
    #[test]
    fn test_compaction() {
        let mut store = CommandStore::new(":memory:").unwrap();
        let config = GhostConfig::default();
        
        // Add low-weight edge
        let node = CommandNode {
            id: 0,
            cmd_hash: hash_string("test"),
            arg_template: "test".to_string(),
            cwd: "/tmp".to_string(),
            cwd_hash: simple_hash("/tmp"),
            git_branch: None,
            k8s_context: None,
            env_sig: 0,
            exit_code: 0,
            duration_ms: 10,
            timestamp: 1000000,
            time_of_day: 10,
            user_note: None,
        };
        
        let id1 = store.insert_command(&node).unwrap();
        let id2 = store.insert_command(&node).unwrap();
        
        store.upsert_edge(id1, id2, 1000000).unwrap();
        
        // Set very low weight
        store.adjust_edge_weight(id1, id2, -0.96).unwrap();
        
        // Compact
        let mut manager = CompactionManager::new(store, config);
        let stats = manager.compact().unwrap();
        
        assert_eq!(stats.edges_removed, 1); // Low weight edge removed
    }
}
