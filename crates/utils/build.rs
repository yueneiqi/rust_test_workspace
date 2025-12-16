//! Build script for testing cargo-buckal build script handling

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-env-changed=TEST_BUILD_VAR");
    println!("cargo:rerun-if-changed=build.rs");
    
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest_path = Path::new(&out_dir).join("build_info.rs");
    
    let build_info = format!(
        r#"
        pub const BUILD_VERSION: &str = "{}";
        pub const BUILD_TIMESTAMP: &str = "{}";
        pub const BUILD_TARGET: &str = "{}";
        "#,
        env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string()),
        chrono::Utc::now().to_rfc3339(),
        env::var("TARGET").unwrap_or_else(|_| "unknown".to_string())
    );
    
    fs::write(&dest_path, build_info).expect("Failed to write build info");
    println!("cargo:rustc-cfg=feature=\"build_script\"");
    
    // Test platform-specific configuration
    if cfg!(target_os = "linux") {
        println!("cargo:rustc-cfg=is_unix_build");
    }

    if cfg!(target_os = "windows") {
        println!("cargo:rustc-cfg=is_windows_build");
    }
    
    // Add some custom compile flags
    println!("cargo:rustc-cfg=custom_feature");
}
