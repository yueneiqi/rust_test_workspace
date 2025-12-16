//! Shared utilities and types for testing cargo-buckal

pub mod types {
    use serde::{Deserialize, Serialize};
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SharedData {
        pub id: u64,
        pub name: String,
        pub value: f64,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum SharedEnum {
        VariantA(String),
        VariantB(u32),
        VariantC { x: f64, y: f64 },
    }
}

pub mod utils {
    use crate::types::SharedData;
    
    pub fn process_shared_data(data: &SharedData) -> String {
        format!("{}: {}", data.name, data.value)
    }
    
    pub fn validate_shared_data(data: &SharedData) -> bool {
        !data.name.is_empty() && data.value > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_process_shared_data() {
        let data = types::SharedData {
            id: 1,
            name: "test".to_string(),
            value: 42.0,
        };
        
        let result = utils::process_shared_data(&data);
        assert_eq!(result, "test: 42");
    }
    
    #[test]
    fn test_validate_shared_data() {
        let valid_data = types::SharedData {
            id: 1,
            name: "test".to_string(),
            value: 42.0,
        };
        
        let invalid_data = types::SharedData {
            id: 1,
            name: "".to_string(),
            value: -1.0,
        };
        
        assert!(utils::validate_shared_data(&valid_data));
        assert!(!utils::validate_shared_data(&invalid_data));
    }
}
