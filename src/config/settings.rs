use crate::config::Config;
use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(flatten)]
    pub config: Config,
    pub config_path: Option<PathBuf>,
}

impl Settings {
    pub fn load(config_path: &Option<PathBuf>) -> Result<Self> {
        let config_path = if let Some(path) = config_path {
            path.clone()
        } else {
            get_default_config_path()?
        };
        
        let config = if config_path.exists() {
            let config_str = fs::read_to_string(&config_path)
                .with_context(|| format!("Failed to read config file: {}", config_path.display()))?;
            
            toml::from_str(&config_str)
                .with_context(|| format!("Failed to parse config file: {}", config_path.display()))?
        } else {
            Config::default()
        };
        
        Ok(Self {
            config,
            config_path: Some(config_path),
        })
    }
    
    pub fn save(&self) -> Result<()> {
        if let Some(ref config_path) = self.config_path {
            // Create parent directories if they don't exist
            if let Some(parent) = config_path.parent() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create config directory: {}", parent.display()))?;
            }
            
            let config_str = toml::to_string_pretty(&self.config)
                .with_context(|| "Failed to serialize config")?;
            
            fs::write(config_path, config_str)
                .with_context(|| format!("Failed to write config file: {}", config_path.display()))?;
        }
        
        Ok(())
    }
    
    pub fn init_default_config() -> Result<PathBuf> {
        let config_path = get_default_config_path()?;
        let settings = Settings {
            config: Config::default(),
            config_path: Some(config_path.clone()),
        };
        
        settings.save()?;
        Ok(config_path)
    }
}

fn get_default_config_path() -> Result<PathBuf> {
    let proj_dirs = ProjectDirs::from("com", "sourcedump", "sourcedump")
        .ok_or_else(|| anyhow::anyhow!("Failed to determine project directories"))?;
    
    let config_dir = proj_dirs.config_dir();
    fs::create_dir_all(config_dir)
        .with_context(|| format!("Failed to create config directory: {}", config_dir.display()))?;
    
    Ok(config_dir.join("config.toml"))
}