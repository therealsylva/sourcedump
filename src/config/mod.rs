use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub scan: ScanConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanConfig {
    pub max_file_size_bytes: Option<usize>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scan: ScanConfig {
                // Default 10MB limit
                max_file_size_bytes: Some(10 * 1024 * 1024),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub config: Config,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            config: Config::default(),
        }
    }
}