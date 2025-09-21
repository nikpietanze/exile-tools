use std::path::PathBuf;
use std::fs;
use std::time::SystemTime;
use serde::{Deserialize, Serialize};
use crate::error::{ExileError, Result};
use crate::types::{Config, HostState, UpdateInfo, UpdateState, Widget, ZOrder, WantState};

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigManager {
    config_dir: PathBuf,
    config_file: PathBuf,
    #[serde(skip)]
    last_saved_config: Option<Config>,
    #[serde(skip)]
    last_save_time: Option<SystemTime>,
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
            last_saved_config: None,
            last_save_time: None,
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
                state: UpdateState::Initial,
            },
            contents,
        })
    }

    pub fn load_typed_config(&self) -> Result<Config> {
        match self.load_config()? {
            Some(contents) => {
                let config: Config = serde_json::from_str(&contents)?;
                config.validate().map_err(|e| ExileError::Config(e))?;
                Ok(config)
            }
            None => Ok(Config::default()),
        }
    }

    pub fn save_typed_config(&mut self, config: &Config, is_temporary: bool) -> Result<()> {
        config.validate().map_err(|e| ExileError::Config(e))?;
        
        // Don't save while exclusive widget is showing
        if config.widgets.iter().any(|w| {
            matches!(w.wm_zorder, Some(ZOrder::Exclusive)) && w.wm_wants == WantState::Show
        }) {
            log::debug!("Skipping config save while exclusive widget is showing");
            return Ok(());
        }

        // Only save if config actually changed
        if let Some(ref last_config) = self.last_saved_config {
            if last_config == config {
                log::debug!("Config unchanged, skipping save");
                return Ok(());
            }
        }

        let contents = serde_json::to_string_pretty(config)?;
        self.save_config(&contents, is_temporary)?;
        
        // Update tracking
        self.last_saved_config = Some(config.clone());
        self.last_save_time = Some(SystemTime::now());
        
        Ok(())
    }

    pub fn load_config_with_migration(&self) -> Result<Config> {
        match self.load_config()? {
            Some(contents) => {
                let mut config: Config = serde_json::from_str(&contents)
                    .map_err(|e| ExileError::Config(format!("Config parse error: {}", e)))?;

                // Simple migration logic
                if config.config_version < 27 {
                    log::info!("Migrating config from version {} to 27", config.config_version);
                    
                    // Ensure default widget exists
                    if config.widgets.is_empty() {
                        config.widgets.push(Widget {
                            wm_id: 1,
                            wm_type: "widget-menu".to_string(),
                            wm_title: "Main Menu".to_string(),
                            wm_wants: WantState::Show,
                            wm_zorder: Some(ZOrder::Number(1)),
                            wm_flags: vec![],
                        });
                    }
                    
                    config.config_version = 27;
                }
                
                config.validate().map_err(|e| ExileError::Config(e))?;
                Ok(config)
            }
            None => {
                log::info!("No config file found, using defaults");
                Ok(Config::default())
            }
        }
    }

    pub fn validate_config_directory(&self) -> Result<()> {
        if !self.config_dir.exists() {
            fs::create_dir_all(&self.config_dir)?;
        }

        // Test write permission
        let test_file = self.config_dir.join(".write_test");
        fs::write(&test_file, "test")?;
        fs::remove_file(&test_file)?;

        Ok(())
    }

    pub fn create_backup(&self) -> Result<PathBuf> {
        self.backup_config()
    }

    pub fn get_config_size(&self) -> Result<u64> {
        if !self.config_file.exists() {
            return Ok(0);
        }
        
        let metadata = fs::metadata(&self.config_file)?;
        Ok(metadata.len())
    }

    pub fn is_config_externally_modified(&self) -> Result<bool> {
        if !self.config_file.exists() {
            return Ok(false);
        }

        let metadata = fs::metadata(&self.config_file)?;
        let file_modified = metadata.modified()?;
        
        match self.last_save_time {
            Some(last_save) => Ok(file_modified > last_save),
            None => Ok(true),
        }
    }

    pub fn can_save_now(&self) -> bool {
        match self.last_save_time {
            Some(last_time) => {
                last_time.elapsed().map_or(true, |elapsed| elapsed.as_millis() >= 100)
            }
            None => true,
        }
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