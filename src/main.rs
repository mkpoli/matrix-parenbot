use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use matrix_parenbot::bot;
use matrix_parenbot::config::Config;

#[derive(Debug, Parser)]
#[command(name = "matrix-parenbot", version, about = "Matrix bot that closes unmatched parentheses")]
struct Cli {
    /// Path to the TOML configuration file.
    #[arg(short, long, env = "PARENBOT_CONFIG", default_value = "/data/config.toml")]
    config: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    let config = Config::load(&cli.config)?;
    bot::run(config).await
}
