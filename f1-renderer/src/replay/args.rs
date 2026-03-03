use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Clone, Debug, Copy, ValueEnum, PartialEq, Eq)]
pub enum SessionType {
    Race,
    Qualifying,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Backward-compatible positional data path
    pub positional_data_path: Option<PathBuf>,

    /// Path to replay data payload
    #[arg(long = "data-path")]
    pub data_path: Option<PathBuf>,

    /// Session type (race or qualifying)
    #[arg(long, value_enum)]
    pub session_type: Option<SessionType>,

    /// Track slug (e.g., abu-dhabi, monaco)
    #[arg(long)]
    pub track: Option<String>,
}

impl Args {
    pub fn resolved_data_path(&self) -> anyhow::Result<PathBuf> {
        self.data_path
            .clone()
            .or_else(|| self.positional_data_path.clone())
            .ok_or_else(|| {
                anyhow::anyhow!("Missing replay data path. Use positional path or --data-path.")
            })
    }
}

pub fn parse_args() -> Args {
    Args::parse()
}
