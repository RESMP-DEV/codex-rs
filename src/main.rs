//! Codex-RS CLI entry point
//!
//! A Rust-based coding agent combining features from Aider, Hermes Agent, and CCR-Rust.

use anyhow::Result;
use clap::Parser;
use codex_rs::Cli;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with(fmt::layer())
        .init();

    // Parse CLI args and run
    let cli = Cli::parse();
    cli.run().await?;

    Ok(())
}
