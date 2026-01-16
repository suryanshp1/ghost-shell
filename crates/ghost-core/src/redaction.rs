use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::HashMap;

/// Gitleaks-inspired secret patterns (Layer 1)
static SECRET_PATTERNS: Lazy<Vec<(Regex, &'static str)>> = Lazy::new(|| {
    vec![
        // AWS
        (Regex::new(r"(?i)(aws_access_key_id|aws_secret_access_key)\s*[:=]\s*[\w/+=]{16,}").unwrap(), "AWS_KEY"),
        (Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(), "AWS_ACCESS_KEY"),
        
        // GitHub
        (Regex::new(r"ghp_[a-zA-Z0-9]{36}").unwrap(), "GITHUB_PAT"),
        (Regex::new(r"gh[pousr]_[a-zA-Z0-9]{36}").unwrap(), "GITHUB_TOKEN"),
        
        // OpenAI
        (Regex::new(r"sk-[a-zA-Z0-9]{20,}").unwrap(), "OPENAI_KEY"),
        
        // Generic API keys
        (Regex::new(r#"(?i)(api[_-]?key|apikey)\s*[:=]\s*['"]?([a-zA-Z0-9_\-]{20,})['"]?"#).unwrap(), "API_KEY"),
        
        // JWT Tokens
        (Regex::new(r"Bearer\s+[a-zA-Z0-9\-._~+/]+=*").unwrap(), "JWT_TOKEN"),
        
        // Generic secrets
        (Regex::new(r#"(?i)(password|passwd|pwd|secret|token)\s*[:=]\s*['"]?([^\s'"]{8,})['"]?"#).unwrap(), "SECRET"),
        
        // Private keys
        (Regex::new(r"-----BEGIN\s+(RSA|DSA|EC|OPENSSH)\s+PRIVATE KEY-----").unwrap(), "PRIVATE_KEY"),
        
        // Database URLs
        (Regex::new(r"(?i)(postgres|mysql|mongodb)://[^:]+:[^@]+@").unwrap(), "DB_URL"),
    ]
});

/// Calculate Shannon entropy for a string
fn shannon_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    
    let mut char_counts: HashMap<char, usize> = HashMap::new();
    for c in s.chars() {
        *char_counts.entry(c).or_insert(0) += 1;
    }
    
    let len = s.len() as f64;
    char_counts.values()
        .map(|&count| {
            let p = count as f64 / len;
            -p * p.log2()
        })
        .sum()
}

/// Check if a string is likely a secret based on entropy (Layer 2)
fn is_likely_secret(s: &str) -> bool {
    if s.len() < 16 {
        return false;
    }
    
    // High entropy threshold
    let entropy = shannon_entropy(s);
    entropy > 3.5
}

/// Redacted secret information
#[derive(Debug, Clone)]
pub struct RedactedSecret {
    pub placeholder: String,
    pub pattern_name: String,
    pub original_length: usize,
}

/// Command redactor with 3-layer defense
pub struct CommandRedactor {
    custom_patterns: Vec<(Regex, String)>,
}

impl CommandRedactor {
    pub fn new() -> Self {
        Self {
            custom_patterns: Vec::new(),
        }
    }
    
    /// Load custom patterns from user config
    pub fn load_custom_patterns(&mut self, patterns: HashMap<String, String>) {
        for (name, pattern) in patterns {
            if let Ok(regex) = Regex::new(&pattern) {
                self.custom_patterns.push((regex, name));
            }
        }
    }
    
    /// Redact secrets from a command and return the template + secrets found
    pub fn redact(&self, cmd: &str) -> (String, Vec<RedactedSecret>) {
        let mut redacted = cmd.to_string();
        let mut secrets = Vec::new();
        
        // Layer 1: Gitleaks patterns
        for (pattern, name) in SECRET_PATTERNS.iter() {
            let mut placeholder_count = 0;
            redacted = pattern.replace_all(&redacted, |caps: &regex::Captures| {
                let secret = caps.get(0).unwrap().as_str();
                placeholder_count += 1;
                let placeholder = format!("${}_{}", name, placeholder_count);
                
                secrets.push(RedactedSecret {
                    placeholder: placeholder.clone(),
                    pattern_name: name.to_string(),
                    original_length: secret.len(),
                });
                
                placeholder
            }).to_string();
        }
        
        // Layer 3: Custom patterns (before entropy to avoid false positives on placeholders)
        for (pattern, name) in &self.custom_patterns {
            let mut placeholder_count = 0;
            redacted = pattern.replace_all(&redacted, |caps: &regex::Captures| {
                let secret = caps.get(0).unwrap().as_str();
                placeholder_count += 1;
                let placeholder = format!("${}_CUSTOM_{}", name, placeholder_count);
                
                secrets.push(RedactedSecret {
                    placeholder: placeholder.clone(),
                    pattern_name: format!("custom_{}", name),
                    original_length: secret.len(),
                });
                
                placeholder
            }).to_string();
        }
        
        // Layer 2: Entropy-based detection (on remaining words)
        let words: Vec<&str> = redacted.split_whitespace().collect();
        let mut final_redacted = redacted.clone();
        
        for (i, word) in words.iter().enumerate() {
            // Skip if already a placeholder
            if word.starts_with('$') {
                continue;
            }
            
            // Remove common prefixes/suffixes
            let cleaned = word.trim_matches(|c: char| !c.is_alphanumeric());
            
            if is_likely_secret(cleaned) {
                let placeholder = format!("$HIGH_ENTROPY_{}", i);
                secrets.push(RedactedSecret {
                    placeholder: placeholder.clone(),
                    pattern_name: "entropy".to_string(),
                    original_length: cleaned.len(),
                });
                final_redacted = final_redacted.replace(word, &placeholder);
            }
        }
        
        (final_redacted, secrets)
    }
    
    /// Hash the redacted command for storage
    pub fn hash_command(&self, cmd: &str) -> String {
        let (redacted, _) = self.redact(cmd);
        crate::hash::hash_string(&redacted)
    }
}

impl Default for CommandRedactor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_aws_key_redaction() {
        let redactor = CommandRedactor::new();
        let (redacted, secrets) = redactor.redact(
            "export AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
        );
        assert!(redacted.contains("$AWS_KEY"));
        assert_eq!(secrets.len(), 1);
    }
    
    #[test]
    fn test_github_pat_redaction() {
        let redactor = CommandRedactor::new();
        let (redacted, secrets) = redactor.redact(
            "git push https://ghp_1234567890abcdefghijklmnopqrstuvwxyz@github.com/user/repo.git"
        );
        assert!(redacted.contains("$GITHUB_PAT"));
        assert!(secrets.len() > 0);
    }
    
    #[test]
    fn test_entropy_detection() {
        assert!(is_likely_secret("xK9mP2vQ8nL5zR7tY3wE"));
        assert!(!is_likely_secret("production"));
    }
    
    #[test]
    fn test_no_false_positives() {
        let redactor = CommandRedactor::new();
        let (redacted, secrets) = redactor.redact("ls -la /tmp/test");
        assert_eq!(redacted, "ls -la /tmp/test");
        assert_eq!(secrets.len(), 0);
    }
}
