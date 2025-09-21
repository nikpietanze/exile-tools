use std::path::PathBuf;
use std::fs;
use serde::{Deserialize, Serialize};
use crate::error::{ExileError, Result};

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigManager {
    config_dir: PathBuf,
    config_file: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HostState {
    pub version: String,
    pub updater: UpdateInfo,
    pub contents: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub state: String,
}

impl ConfigManager {
    pub fn new() -> Result<Self> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| ExileError::System("Could not find config directory".to_string()))?
            .join("exile-tools");

        let config_file = config_dir.join("config.json");

        // Ensure config directory exists
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
        }

        Ok(Self {
            config_dir,
            config_file,
        })
    }

    pub fn get_config_path(&self) -> &PathBuf {
        &self.config_file
    }

    pub fn load_config(&self) -> Result<Option<String>> {
        if !self.config_file.exists() {
            return Ok(None);
        }

        let contents = fs::read_to_string(&self.config_file)?;
        Ok(Some(contents))
    }

    pub fn save_config(&self, contents: &str, _is_temporary: bool) -> Result<()> {
        // Validate JSON before saving
        let _: serde_json::Value = serde_json::from_str(contents)
            .map_err(|e| ExileError::Config(format!("Invalid JSON: {}", e)))?;

        fs::write(&self.config_file, contents)?;
        log::info!("Config saved to {:?}", self.config_file);
        Ok(())
    }

    pub fn get_host_state(&self) -> Result<HostState> {
        let contents = self.load_config()?;
        
        Ok(HostState {
            version: env!("CARGO_PKG_VERSION").to_string(),
            updater: UpdateInfo {
                state: "initial".to_string(),
            },
            contents,
        })
    }

    pub fn backup_config(&self) -> Result<PathBuf> {
        if !self.config_file.exists() {
            return Err(ExileError::Config("No config file to backup".to_string()));
        }

        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let backup_file = self.config_dir.join(format!("config_backup_{}.json", timestamp));
        
        fs::copy(&self.config_file, &backup_file)?;
        log::info!("Config backed up to {:?}", backup_file);
        
        Ok(backup_file)
    }
}

// Add chrono dependency
impl Default for ConfigManager {
    fn default() -> Self {
        Self::new().expect("Failed to initialize config manager")
    }
}