//! Integration tests for shared crate

use rust_test_shared::{types::SharedData, utils};

#[test]
fn test_integration() {
    let data = SharedData {
        id: 1,
        name: "integration".to_string(),
        value: 100.0,
    };
    
    let processed = utils::process_shared_data(&data);
    assert!(processed.contains("integration"));
    assert!(processed.contains("100"));
    
    assert!(utils::validate_shared_data(&data));
}
