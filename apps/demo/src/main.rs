//! Demo application for testing cargo-buckal

use rust_test_shared::{types::SharedData, utils};

fn main() {
    println!("Rust Test Demo Application");
    
    let data = SharedData {
        id: 1,
        name: "demo".to_string(),
        value: 2.71,
    };
    
    println!("Shared data: {:?}", data);
    println!("Processed: {}", utils::process_shared_data(&data));
    println!("Valid: {}", utils::validate_shared_data(&data));
    
    println!("Demo completed successfully!");
}
