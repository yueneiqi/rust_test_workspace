//! CLI binary for testing build script functionality

use rust_test_utils::Config;
use serde_json;
use std::env;

fn main() {
    println!("Test Utils CLI");
    println!("Environment: {:?}", env::args().collect::<Vec<_>>());
    
    let config = Config::default();
    let json = serde_json::to_string(&config).unwrap();
    println!("Generated config: {}", json);
}
