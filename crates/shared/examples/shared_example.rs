//! Example demonstrating shared crate usage

use rust_test_shared::{types::SharedData, utils};

fn main() {
    let data = SharedData {
        id: 1,
        name: "example".to_string(),
        value: 3.14,
    };
    
    println!("Processing shared data:");
    println!("Input: {:?}", data);
    println!("Output: {}", utils::process_shared_data(&data));
    println!("Valid: {}", utils::validate_shared_data(&data));
}
