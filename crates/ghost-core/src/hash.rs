use std::collections::HashMap;

/// Compute Blake3 hash of a string
pub fn hash_string(s: &str) -> String {
    let hash = blake3::hash(s.as_bytes());
    hex::encode(hash.as_bytes())
}

/// Compute a simple hash for quick lookups
pub fn simple_hash(s: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

/// Compute environment signature (hash of env keys only, not values)
pub fn env_signature(env: &HashMap<String, String>) -> u64 {
    let mut keys: Vec<&String> = env.keys().collect();
    keys.sort();
    let key_string = keys.iter().map(|s| s.as_str()).collect::<Vec<&str>>().join(",");
    simple_hash(&key_string)
}

// Re-export hex for convenience
pub use hex;
