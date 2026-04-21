
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing_subscriber;

use cli::{Storage, Result};
use cli::commands::*;

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "Async todo manager built in Rust", long_about = None)]
#[command(version)]
struct Cli {
    /// Path to store todos (default: ~/.todos/data.json)
    #[arg(global = true, short, long)]
    data: Option<PathBuf>,

    /// Enable debug logging
    #[arg(global = true, long)]
    debug: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {

    Add(AddArgs),
    List(ListArgs),
    Complete(CompleteArgs),
    Delete(DeleteArgs),
    Export(ExportArgs), 
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let log_level = if cli.debug { "debug" } else { "info" };
    tracing_subscriber::fmt()
        .with_env_filter(log_level)
        .init();

    // Determine storage path
    let data_path = cli.data.unwrap_or_else(|| {
        let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push(".todos");
        path.push("data.json");
        path
    });

    let storage = Storage::new(data_path);

    match cli.command {
        Commands::Add(args) => handle_add(args, &storage).await?,
        Commands::List(args) => handle_list(args, &storage).await?,
        Commands::Complete(args) => handle_complete(args, &storage).await?,
        Commands::Delete(args) => handle_delete(args, &storage).await?,
        Commands::Export(args) => handle_export(args, &storage).await?,
    }

    Ok(())
}