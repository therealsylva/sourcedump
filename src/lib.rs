use crate::cli::Cli;
use crate::core::{Scanner, Dumper};
use crate::config::Settings;
use anyhow::Result;
use log;

pub mod cli;
pub mod core;
pub mod config;

pub async fn run(cli: Cli) -> Result<()> {
    log::info!("Starting Sourcedump v2.0");

    let settings = Settings::default();

    let path = if let Some(p) = cli.path {
        p
    } else {
        std::env::current_dir()?
    };

    log::info!("Scanning path: {:?}", path);

    let scanner = Scanner::new(path, settings, cli.include_patterns, cli.exclude_patterns)?;
    let files = scanner.scan().await?;

    log::info!("Found {} files to dump", files.len());

    if files.is_empty() {
        println!("No files found matching criteria.");
        return Ok(());
    }

    let dumper = Dumper::new(cli.format);
    dumper.dump(files, cli.output).await?;

    Ok(())
}