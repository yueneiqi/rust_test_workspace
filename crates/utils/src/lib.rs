//! Utility functions and shared types for the test workspace.
//! This crate demonstrates build script usage and various Rust features.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use regex::Regex;
use std::collections::HashMap;

/// Shared configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub settings: HashMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            created_at: Utc::now(),
            settings: HashMap::new(),
        }
    }
}

/// Database connection wrapper
pub struct DatabaseConnection {
    url: String,
    connected: bool,
}

impl DatabaseConnection {
    pub async fn connect(url: &str) -> Result<Self, anyhow::Error> {
        // Simulate connection logic
        Ok(Self {
            url: url.to_string(),
            connected: true,
        })
    }
    
    pub async fn save_data(&self, data: &str) -> Result<(), anyhow::Error> {
        if !self.connected {
            return Err(anyhow::anyhow!("Not connected to database"));
        }
        
        // Simulate saving data
        Ok(())
    }
}

/// Utility function for string processing
pub fn sanitize_input(input: &str) -> String {
    input.trim().to_lowercase().replace(" ", "_")
}

/// Regex-based email validation
pub fn is_valid_email(email: &str) -> bool {
    let re = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    re.is_match(email)
}

/// Platform-specific functionality
#[cfg(target_os = "linux")]
pub fn get_platform_info() -> String {
    "Linux platform".to_string()
}

#[cfg(target_os = "windows")]
pub fn get_platform_info() -> String {
    "Windows platform".to_string()
}

#[cfg(target_os = "macos")]
pub fn get_platform_info() -> String {
    "macOS platform".to_string()
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
pub fn get_platform_info() -> String {
    "Unknown platform".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sanitize_input() {
        assert_eq!(sanitize_input("  Hello World  "), "hello_world");
        assert_eq!(sanitize_input("Test Input"), "test_input");
    }
    
    #[test]
    fn test_email_validation() {
        assert!(is_valid_email("test@example.com"));
        assert!(!is_valid_email("invalid-email"));
        assert!(!is_valid_email("test@"));
    }
}
