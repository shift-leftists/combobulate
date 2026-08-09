use clap::{Parser, Subcommand};

mod commands;

#[derive(Parser)]
#[command(
    name = "combobulate",
    about = "Governance and configuration management"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Synchronize configuration from trust repositories
    Sync,
    /// Check configuration compliance
    Check,
    /// Validate manifests and configuration
    Validate,
    /// Bootstrap a new project configuration
    Bootstrap,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Sync => commands::sync::run(),
        Commands::Check => commands::check::run(),
        Commands::Validate => commands::validate::run(),
        Commands::Bootstrap => commands::bootstrap::run(),
    }
}
