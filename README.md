# Rust Test Workspace for cargo-buckal

This test workspace is designed to validate cargo-buckal functionality with various Rust project patterns.

## Project Structure

```
rust_test_workspace/
├── Cargo.toml                 # Workspace manifest
├── .buckconfig                # Buck2 configuration
├── crates/                    # Library crates
│   ├── core/                 # Core business logic
│   ├── utils/                # Utility functions with build script
│   ├── cli/                  # CLI application
│   └── shared/               # Shared types and utilities
└── apps/                     # Executable applications
    └── demo/                 # Demo CLI application
```

## Crates Overview

### Core Crates

- **rust-test-core** (`crates/core/`)
  - Main business logic
  - Depends on: utils, serde, anyhow
  - Tests: async functions, dependency injection

- **rust-test-utils** (`crates/utils/`)
  - Utility functions and shared types
  - **Build script**: Generates build-time constants
  - **Binary**: CLI tool for testing
  - Tests: regex, platform-specific code

- **rust-test-cli** (`crates/cli/`)
  - Command-line interface
  - Depends on: core, clap
  - Tests: argument parsing, async main

- **rust-test-shared** (`crates/shared/`)
  - Shared types and utilities
  - Examples and integration tests

### Application Crates

- **rust-test-demo** (`apps/demo/`)
  - Simple demo application
  - Depends on: shared crate

## Testing cargo-buckal Features

This workspace tests the following cargo-buckal features:

### 1. **First-Party Dependencies**
- Workspace member dependencies
- Cross-crate API usage
- Dependency resolution between workspace members

### 2. **Build Scripts**
- `rust-test-utils` has a build script that:
  - Generates constants at build time
  - Sets conditional compilation flags
  - Handles platform-specific configuration

### 3. **Platform-Specific Code**
- Conditional compilation based on target OS
- Platform-specific features and dependencies

### 4. **Binaries and Examples**
- Multiple binaries in one crate
- Example binaries
- Integration tests

### 5. **Complex Dependency Graph**
- Async dependencies (tokio)
- Serialization (serde)
- CLI parsing (clap)
- UUID and time handling

## Usage

### Running Tests
```bash
# Test the entire workspace
cargo test

# Test specific crate
cargo test -p rust-test-core

# Test with features
cargo test -p rust-test-utils
```

### Building Applications
```bash
# Build demo app
cargo build -p rust-test-demo
```

### Using cargo-buckal

```bash
# Generate Buck2 files for the entire workspace
cargo buckal

# Generate for specific package
cargo buckal -p rust-test-core
```

## Expected cargo-buckal Behavior

### Generated Buck2 Rules

1. **rust_library** for each crate
2. **rust_binary** for each executable
3. **rust_test** for integration tests
4. **buildscript_run** for build scripts
5. **http_archive** for third-party dependencies

### Dependency Handling

- First-party dependencies should be converted to `//path/to/crate:target` format
- Third-party dependencies should use `//rust/crates/name/version:name` format
- Build script dependencies should be properly resolved
- Platform-specific dependencies should be handled correctly

### Build Script Integration

- Build scripts should be executed during Buck2 build
- Generated files should be included in the build
- Environment variables should be passed correctly

## Validation

After running cargo-buckal, validate:

1. **Buck2 files are generated** in each crate directory
2. **Dependencies are correctly resolved**
3. **Build scripts are properly configured**
4. **Buck2 can build the project**: `buck2 build //apps/demo:demo`
5. **Tests can be run**: `buck2 test //crates/core:rust_test_core`

## Troubleshooting

### Common Issues

1. **Build script failures**: Check that all required environment variables are set
2. **Dependency resolution**: Verify that all workspace members are properly configured
3. **Platform-specific code**: Test on different platforms if available

### Debugging

Use `--verbose` flag with cargo-buckal to see detailed output:
```bash
cargo buckal --verbose
```

Check the generated Buck2 files for correctness:
- Verify dependency paths
- Check that all required rules are present
- Ensure proper feature flag handling

## Key Testing Points for cargo-buckal

### 1. `resolve_first_party_label()` Function
This workspace specifically tests the `resolve_first_party_label()` function which:
- Resolves first-party dependencies to Buck2 target labels
- Executes `buck2 targets` commands for dependency discovery
- Handles caching of resolved labels
- Converts Cargo package names to Buck2 target paths

### 2. Build Script Handling
The `rust-test-utils` crate tests:
- Build script rule generation (`buildscript_build`, `buildscript_run`)
- Generated file inclusion
- Environment variable passing
- Platform-specific configuration

### 3. First-Party vs Third-Party Dependencies
The workspace validates:
- Correct resolution of workspace member dependencies
- Proper handling of external crate dependencies
- Mixed dependency scenarios

### 4. Multi-Platform Support
Tests platform-specific dependency generation and resolution.

This test workspace provides a comprehensive validation environment for cargo-buckal's dependency resolution, build script handling, and first-party dependency management features.
