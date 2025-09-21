use std::sync::Arc;
use std::time::Duration;
use parking_lot::RwLock;
use regex::Regex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::time;
use arboard::Clipboard;

use crate::error::{ExileError, Result};

/// Represents a detected Path of Exile item from clipboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoEItem {
    pub raw_text: String,
    pub item_type: ItemType,
    pub name: Option<String>,
    pub base_type: Option<String>,
    pub rarity: ItemRarity,
    pub level: Option<u32>,
    pub quality: Option<u32>,
    pub corrupted: bool,
    pub identified: bool,
    pub item_level: Option<u32>,
    pub sockets: Vec<Socket>,
    pub properties: Vec<ItemProperty>,
    pub requirements: Vec<ItemRequirement>,
    pub mods: Vec<ItemMod>,
    pub description: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ItemType {
    Weapon,
    Armor,
    Accessory,
    Flask,
    Gem,
    Currency,
    Map,
    Jewel,
    Divination,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Socket {
    pub color: SocketColor,
    pub linked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SocketColor {
    Red,
    Green,
    Blue,
    White,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemProperty {
    pub name: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemRequirement {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemMod {
    pub text: String,
    pub tier: Option<u32>,
    pub values: Vec<f64>,
}

/// Configuration for clipboard monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardConfig {
    pub enabled: bool,
    pub restore_clipboard: bool,
    pub check_interval_ms: u64,
    pub item_detection_patterns: Vec<String>,
}

impl Default for ClipboardConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            restore_clipboard: false,
            check_interval_ms: 100, // Check every 100ms
            item_detection_patterns: vec![
                // Basic PoE item patterns
                r"^Item Class:".to_string(),
                r"^Rarity:".to_string(),
                r"--------".to_string(),
            ],
        }
    }
}

/// Manages clipboard monitoring and PoE item detection
pub struct ClipboardMonitor {
    clipboard: Arc<RwLock<Clipboard>>,
    last_content: Arc<RwLock<String>>,
    previous_content: Arc<RwLock<Option<String>>>, // For restoration
    config: Arc<RwLock<ClipboardConfig>>,
    running: Arc<RwLock<bool>>,
    patterns: Arc<RwLock<Vec<Regex>>>,
    app_handle: Option<AppHandle>,
}

impl ClipboardMonitor {
    pub fn new(config: ClipboardConfig) -> Result<Self> {
        let clipboard = Clipboard::new()
            .map_err(|e| ExileError::System(format!("Failed to initialize clipboard: {}", e)))?;

        // Compile regex patterns
        let patterns = config.item_detection_patterns.iter()
            .map(|pattern| Regex::new(pattern))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| ExileError::System(format!("Invalid regex pattern: {}", e)))?;

        Ok(Self {
            clipboard: Arc::new(RwLock::new(clipboard)),
            last_content: Arc::new(RwLock::new(String::new())),
            previous_content: Arc::new(RwLock::new(None)),
            config: Arc::new(RwLock::new(config)),
            running: Arc::new(RwLock::new(false)),
            patterns: Arc::new(RwLock::new(patterns)),
            app_handle: None,
        })
    }

    pub fn set_app_handle(&mut self, app_handle: AppHandle) {
        self.app_handle = Some(app_handle);
    }

    pub fn update_config(&self, config: ClipboardConfig) -> Result<()> {
        // Recompile patterns if they changed
        let patterns = config.item_detection_patterns.iter()
            .map(|pattern| Regex::new(pattern))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| ExileError::System(format!("Invalid regex pattern: {}", e)))?;

        *self.patterns.write() = patterns;
        *self.config.write() = config;
        Ok(())
    }

    pub fn start(&self) -> Result<()> {
        if *self.running.read() {
            return Err(ExileError::System("Clipboard monitor already running".to_string()));
        }

        *self.running.write() = true;
        log::info!("Starting clipboard monitor");

        // Clone Arc references for the monitoring task
        let clipboard = Arc::clone(&self.clipboard);
        let last_content = Arc::clone(&self.last_content);
        let previous_content = Arc::clone(&self.previous_content);
        let config = Arc::clone(&self.config);
        let running = Arc::clone(&self.running);
        let patterns = Arc::clone(&self.patterns);
        let app_handle = self.app_handle.clone();

        // Spawn the monitoring task
        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_millis(100));

            while *running.read() {
                interval.tick().await;

                let (enabled, check_interval) = {
                    let config_guard = config.read();
                    (config_guard.enabled, config_guard.check_interval_ms)
                };

                if !enabled {
                    continue;
                }

                // Update interval if it changed
                if interval.period().as_millis() != check_interval as u128 {
                    interval = time::interval(Duration::from_millis(check_interval));
                }

                // Check clipboard content
                match Self::check_clipboard_content(
                    &clipboard,
                    &last_content,
                    &previous_content,
                    &patterns,
                    &app_handle,
                ).await {
                    Ok(_) => {},
                    Err(e) => {
                        log::error!("Clipboard monitoring error: {}", e);
                        // Continue monitoring despite errors
                    }
                }
            }

            log::info!("Clipboard monitor stopped");
        });

        Ok(())
    }

    pub fn stop(&self) {
        *self.running.write() = false;
        log::info!("Stopping clipboard monitor");
    }

    pub fn is_running(&self) -> bool {
        *self.running.read()
    }

    pub fn get_last_content(&self) -> String {
        self.last_content.read().clone()
    }

    pub fn restore_previous_content(&self) -> Result<()> {
        let previous = self.previous_content.read().clone();
        
        if let Some(content) = previous {
            let mut clipboard = self.clipboard.write();
            clipboard.set_text(&content)
                .map_err(|e| ExileError::System(format!("Failed to restore clipboard: {}", e)))?;
            log::debug!("Restored previous clipboard content");
        }

        Ok(())
    }

    async fn check_clipboard_content(
        clipboard: &Arc<RwLock<Clipboard>>,
        last_content: &Arc<RwLock<String>>,
        previous_content: &Arc<RwLock<Option<String>>>,
        patterns: &Arc<RwLock<Vec<Regex>>>,
        app_handle: &Option<AppHandle>,
    ) -> Result<()> {
        let current_content = {
            let mut clipboard_guard = clipboard.write();
            match clipboard_guard.get_text() {
                Ok(text) => text,
                Err(_) => return Ok(()), // Clipboard might be empty or inaccessible
            }
        };

        let mut last_guard = last_content.write();
        
        // Check if content changed
        if current_content != *last_guard && !current_content.is_empty() {
            // Store previous content for restoration
            if !last_guard.is_empty() {
                *previous_content.write() = Some(last_guard.clone());
            }

            log::debug!("Clipboard content changed, checking for PoE items");

            // Check if it's a PoE item
            if Self::is_poe_item(&current_content, &patterns.read()) {
                log::info!("PoE item detected in clipboard");

                // Parse the item
                match Self::parse_poe_item(&current_content) {
                    Ok(item) => {
                        // Emit event to frontend
                        if let Some(ref app) = app_handle {
                            if let Err(e) = app.emit("poe_item_detected", &item) {
                                log::error!("Failed to emit poe_item_detected event: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        log::warn!("Failed to parse PoE item: {}", e);
                        
                        // Still emit raw text for debugging
                        if let Some(ref app) = app_handle {
                            let raw_item_event = serde_json::json!({
                                "raw_text": current_content,
                                "parse_error": e.to_string()
                            });
                            if let Err(e) = app.emit("poe_item_raw", &raw_item_event) {
                                log::error!("Failed to emit poe_item_raw event: {}", e);
                            }
                        }
                    }
                }
            }

            *last_guard = current_content;
        }

        Ok(())
    }

    fn is_poe_item(text: &str, patterns: &[Regex]) -> bool {
        if patterns.is_empty() {
            // Fallback to basic detection
            return text.contains("Item Class:") || 
                   text.contains("Rarity:") || 
                   text.contains("--------");
        }

        // Check if text matches any of the patterns
        patterns.iter().any(|pattern| pattern.is_match(text))
    }

    fn parse_poe_item(text: &str) -> Result<PoEItem> {
        let lines: Vec<&str> = text.lines().collect();
        let mut item = PoEItem {
            raw_text: text.to_string(),
            item_type: ItemType::Unknown,
            name: None,
            base_type: None,
            rarity: ItemRarity::Normal,
            level: None,
            quality: None,
            corrupted: false,
            identified: true,
            item_level: None,
            sockets: Vec::new(),
            properties: Vec::new(),
            requirements: Vec::new(),
            mods: Vec::new(),
            description: None,
            note: None,
        };

        let mut current_section = ParseSection::Header;
        
        for line in lines {
            let line = line.trim();
            
            if line.is_empty() {
                continue;
            }
            
            if line == "--------" {
                current_section = match current_section {
                    ParseSection::Header => ParseSection::Properties,
                    ParseSection::Properties => ParseSection::Requirements,
                    ParseSection::Requirements => ParseSection::Mods,
                    ParseSection::Mods => ParseSection::Description,
                    ParseSection::Description => ParseSection::Note,
                    ParseSection::Note => ParseSection::Note,
                };
                continue;
            }

            match current_section {
                ParseSection::Header => {
                    Self::parse_header_line(line, &mut item)?;
                }
                ParseSection::Properties => {
                    Self::parse_property_line(line, &mut item);
                }
                ParseSection::Requirements => {
                    Self::parse_requirement_line(line, &mut item);
                }
                ParseSection::Mods => {
                    Self::parse_mod_line(line, &mut item);
                }
                ParseSection::Description => {
                    item.description = Some(line.to_string());
                }
                ParseSection::Note => {
                    item.note = Some(line.to_string());
                }
            }
        }

        Ok(item)
    }

    fn parse_header_line(line: &str, item: &mut PoEItem) -> Result<()> {
        if line.starts_with("Rarity: ") {
            let rarity_str = &line[8..];
            item.rarity = match rarity_str {
                "Normal" => ItemRarity::Normal,
                "Magic" => ItemRarity::Magic,
                "Rare" => ItemRarity::Rare,
                "Unique" => ItemRarity::Unique,
                _ => ItemRarity::Normal,
            };
        } else if line.starts_with("Item Class: ") {
            let class_str = &line[12..];
            item.item_type = Self::parse_item_class(class_str);
        } else if !line.starts_with("Item Class:") && !line.starts_with("Rarity:") {
            // This should be the item name or base type
            if item.name.is_none() {
                item.name = Some(line.to_string());
            } else if item.base_type.is_none() {
                item.base_type = Some(line.to_string());
            }
        }

        Ok(())
    }

    fn parse_item_class(class_str: &str) -> ItemType {
        match class_str {
            s if s.contains("Weapon") => ItemType::Weapon,
            s if s.contains("Armour") || s.contains("Armor") => ItemType::Armor,
            s if s.contains("Ring") || s.contains("Amulet") || s.contains("Belt") => ItemType::Accessory,
            s if s.contains("Flask") => ItemType::Flask,
            s if s.contains("Gem") => ItemType::Gem,
            s if s.contains("Currency") => ItemType::Currency,
            s if s.contains("Map") => ItemType::Map,
            s if s.contains("Jewel") => ItemType::Jewel,
            s if s.contains("Divination") => ItemType::Divination,
            _ => ItemType::Unknown,
        }
    }

    fn parse_property_line(line: &str, item: &mut PoEItem) {
        if line.starts_with("Quality: ") {
            if let Some(quality_str) = line.strip_prefix("Quality: +").and_then(|s| s.strip_suffix("%")) {
                if let Ok(quality) = quality_str.parse::<u32>() {
                    item.quality = Some(quality);
                }
            }
        } else if line.starts_with("Level: ") {
            if let Ok(level) = line[7..].parse::<u32>() {
                item.level = Some(level);
            }
        } else if line.starts_with("Item Level: ") {
            if let Ok(item_level) = line[12..].parse::<u32>() {
                item.item_level = Some(item_level);
            }
        } else if line == "Corrupted" {
            item.corrupted = true;
        } else if line == "Unidentified" {
            item.identified = false;
        } else {
            // Generic property
            let property = ItemProperty {
                name: line.to_string(),
                values: Vec::new(), // TODO: Parse property values
            };
            item.properties.push(property);
        }
    }

    fn parse_requirement_line(line: &str, item: &mut PoEItem) {
        if let Some(colon_pos) = line.find(':') {
            let name = line[..colon_pos].trim();
            let value = line[colon_pos + 1..].trim();
            
            item.requirements.push(ItemRequirement {
                name: name.to_string(),
                value: value.to_string(),
            });
        }
    }

    fn parse_mod_line(line: &str, item: &mut PoEItem) {
        // Basic mod parsing - can be enhanced later
        item.mods.push(ItemMod {
            text: line.to_string(),
            tier: None, // TODO: Parse mod tiers
            values: Vec::new(), // TODO: Extract numeric values
        });
    }
}

#[derive(Debug, Clone, Copy)]
enum ParseSection {
    Header,
    Properties,
    Requirements,
    Mods,
    Description,
    Note,
}

// Tauri command implementations
#[tauri::command]
pub async fn start_clipboard_monitoring(
    clipboard_state: tauri::State<'_, Arc<RwLock<Option<ClipboardMonitor>>>>,
) -> Result<()> {
    let monitor_guard = clipboard_state.read();
    if let Some(ref monitor) = *monitor_guard {
        monitor.start()?;
        Ok(())
    } else {
        Err(ExileError::System("Clipboard monitor not initialized".to_string()))
    }
}

#[tauri::command]
pub async fn stop_clipboard_monitoring(
    clipboard_state: tauri::State<'_, Arc<RwLock<Option<ClipboardMonitor>>>>,
) -> Result<()> {
    let monitor_guard = clipboard_state.read();
    if let Some(ref monitor) = *monitor_guard {
        monitor.stop();
        Ok(())
    } else {
        Err(ExileError::System("Clipboard monitor not initialized".to_string()))
    }
}

#[tauri::command]
pub async fn get_clipboard_status(
    clipboard_state: tauri::State<'_, Arc<RwLock<Option<ClipboardMonitor>>>>,
) -> Result<ClipboardStatus> {
    let monitor_guard = clipboard_state.read();
    if let Some(ref monitor) = *monitor_guard {
        Ok(ClipboardStatus {
            running: monitor.is_running(),
            last_content_length: monitor.get_last_content().len(),
        })
    } else {
        Ok(ClipboardStatus {
            running: false,
            last_content_length: 0,
        })
    }
}

#[tauri::command]
pub async fn restore_clipboard(
    clipboard_state: tauri::State<'_, Arc<RwLock<Option<ClipboardMonitor>>>>,
) -> Result<()> {
    let monitor_guard = clipboard_state.read();
    if let Some(ref monitor) = *monitor_guard {
        monitor.restore_previous_content()
    } else {
        Err(ExileError::System("Clipboard monitor not initialized".to_string()))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ClipboardStatus {
    pub running: bool,
    pub last_content_length: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_poe_item_detection() {
        let poe_text = r#"Rarity: Rare
Viper Gyre
Rustic Sash
--------
Requirements:
Level: 25
--------
+25 to maximum Life
+15% to Fire Resistance
--------
Belt"#;

        let patterns = vec![
            Regex::new(r"^Rarity:").unwrap(),
            Regex::new(r"--------").unwrap(),
        ];

        assert!(ClipboardMonitor::is_poe_item(poe_text, &patterns));
        
        let non_poe_text = "This is just regular text";
        assert!(!ClipboardMonitor::is_poe_item(non_poe_text, &patterns));
    }

    #[test]
    fn test_item_parsing() {
        let poe_text = r#"Rarity: Rare
Viper Gyre
Rustic Sash
--------
Requirements:
Level: 25
--------
+25 to maximum Life
+15% to Fire Resistance"#;

        let item = ClipboardMonitor::parse_poe_item(poe_text).unwrap();
        
        assert_eq!(item.rarity, ItemRarity::Rare);
        assert_eq!(item.name, Some("Viper Gyre".to_string()));
        assert_eq!(item.base_type, Some("Rustic Sash".to_string()));
        assert!(!item.mods.is_empty());
    }

    #[test]
    fn test_clipboard_config() {
        let config = ClipboardConfig::default();
        assert!(config.enabled);
        assert_eq!(config.check_interval_ms, 100);
        assert!(!config.item_detection_patterns.is_empty());
    }
}