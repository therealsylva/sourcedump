use clap::{Parser};
use std::path::PathBuf;

use crate::core::OutputFormat;

#[derive(Parser)]
#[command(name = "sourcedump")]
#[command(about = "High-performance source code repository indexer")]
#[command(version)]
pub struct Cli {
    #[arg(short, long)]
    pub path: Option<PathBuf>,

    #[arg(short, long)]
    pub output: Option<PathBuf>,

    #[arg(short, long, default_value = "text")]
    pub format: OutputFormat,

    #[arg(long)]
    pub include_patterns: Vec<String>,

    #[arg(long)]
    pub exclude_patterns: Vec<String>,
}