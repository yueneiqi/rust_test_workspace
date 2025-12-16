//! CLI application for testing cargo-buckal

use clap::{Parser, Subcommand};
use rust_test_core::{AppConfig, CoreService};
use tracing_subscriber;
use anyhow::Result;

#[derive(Parser)]
#[command(name = "rust-test-cli")]
#[command(about = "A test CLI application for cargo-buckal")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    #[arg(short, long)]
    debug: bool,
}

#[derive(Subcommand)]
enum Commands {
    Process {
        input: String,
    },
    Config {
        #[arg(short, long)]
        show: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    let config = AppConfig {
        debug: cli.debug,
        ..Default::default()
    };
    
    match cli.command {
        Commands::Process { input } => {
            let service = CoreService::new(config).await?;
            let result = service.process_data(&input).await?;
            println!("Result: {}", result);
        }
        Commands::Config { show } => {
            if show {
                println!("Config: {:?}", config);
            }
        }
    }
    
    Ok(())
}
