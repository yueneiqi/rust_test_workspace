//! Core business logic for the test workspace.
//! This demonstrates various dependency patterns that cargo-buckal should handle.

use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};
use rust_test_utils::{Config, DatabaseConnection};

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub app_name: String,
    pub version: String,
    pub debug: bool,
    pub database_url: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_name: "rust-test-app".to_string(),
            version: "0.1.0".to_string(),
            debug: cfg!(debug_assertions),
            database_url: "sqlite://test.db".to_string(),
        }
    }
}

/// Core application service
pub struct CoreService {
    config: AppConfig,
    db: DatabaseConnection,
}

impl CoreService {
    pub async fn new(config: AppConfig) -> Result<Self, anyhow::Error> {
        info!("Initializing core service with config: {:?}", config);
        
        let db = DatabaseConnection::connect(&config.database_url).await?;
        
        Ok(Self { config, db })
    }
    
    pub async fn process_data(&self, input: &str) -> Result<String, anyhow::Error> {
        debug!("Processing data: {}", input);
        
        if input.is_empty() {
            warn!("Empty input received");
            return Err(anyhow::anyhow!("Input cannot be empty"));
        }
        
        let processed = format!("Processed: {}", input.to_uppercase());
        
        // Simulate some core logic
        self.db.save_data(&processed).await?;
        
        info!("Data processed successfully: {}", processed);
        Ok(processed)
    }
    
    pub fn get_config(&self) -> &AppConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio;
    
    #[tokio::test]
    async fn test_core_service() {
        let config = AppConfig::default();
        let service = CoreService::new(config).await.unwrap();
        
        let result = service.process_data("hello world").await.unwrap();
        assert!(result.contains("PROCESSED: HELLO WORLD"));
    }
    
    #[test]
    fn test_config_default() {
        let config = AppConfig::default();
        assert_eq!(config.app_name, "rust-test-app");
        assert_eq!(config.version, "0.1.0");
    }
}
