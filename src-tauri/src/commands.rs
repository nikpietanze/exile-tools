use tauri::{AppHandle, State, Emitter};
use std::sync::Mutex;
use serde::{Deserialize, Serialize};

use crate::config::ConfigManager;
use crate::types::{HostState, SystemInfo, Config};
use crate::error::Result;

// Global state for config manager
type ConfigState = Mutex<ConfigManager>;

#[derive(Debug, Serialize, Deserialize)]
pub struct SaveConfigRequest {
    pub contents: String,
    pub is_temporary: bool,
}

// Remove duplicate SystemInfo - now using the one from types.rs

#[derive(Debug, Serialize, Deserialize)]
pub struct ProxyRequest {
    pub url: String,
    pub options: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProxyResponse {
    pub status: u16,
    pub headers: std::collections::HashMap<String, String>,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportFileRequest {
    pub file_name: String,
    pub file_data: Vec<u8>,
}

// Configuration commands
#[tauri::command]
pub async fn get_config(config_state: State<'_, ConfigState>) -> Result<HostState> {
    let config_manager = config_state.lock().unwrap();
    config_manager.get_host_state()
}

#[tauri::command]
pub async fn get_typed_config(config_state: State<'_, ConfigState>) -> Result<Config> {
    let config_manager = config_state.lock().unwrap();
    config_manager.load_config_with_migration()
}

#[tauri::command]
pub async fn save_typed_config(
    config: Config,
    config_state: State<'_, ConfigState>,
    app_handle: AppHandle,
) -> Result<()> {
    let mut config_manager = config_state.lock().unwrap();
    
    // Save the config
    config_manager.save_typed_config(&config, false)?;
    
    // Emit config changed event
    app_handle.emit("config_changed", &config)
        .map_err(|e| crate::error::ExileError::System(format!("Failed to emit config_changed event: {}", e)))?;
    
    Ok(())
}

#[tauri::command]
pub async fn validate_config_directory(config_state: State<'_, ConfigState>) -> Result<()> {
    let config_manager = config_state.lock().unwrap();
    config_manager.validate_config_directory()
}

#[tauri::command]
pub async fn backup_config(config_state: State<'_, ConfigState>) -> Result<String> {
    let config_manager = config_state.lock().unwrap();
    let backup_path = config_manager.create_backup()?;
    Ok(backup_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn get_config_info(config_state: State<'_, ConfigState>) -> Result<ConfigInfo> {
    let config_manager = config_state.lock().unwrap();
    
    let size = config_manager.get_config_size()?;
    let externally_modified = config_manager.is_config_externally_modified()?;
    let can_save = config_manager.can_save_now();
    let config_path = config_manager.get_config_path().to_string_lossy().to_string();
    
    Ok(ConfigInfo {
        file_path: config_path,
        file_size_bytes: size,
        externally_modified,
        can_save_now: can_save,
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigInfo {
    pub file_path: String,
    pub file_size_bytes: u64,
    pub externally_modified: bool,
    pub can_save_now: bool,
}

#[tauri::command]
pub async fn save_config(
    request: SaveConfigRequest,
    config_state: State<'_, ConfigState>,
) -> Result<()> {
    let config_manager = config_state.lock().unwrap();
    config_manager.save_config(&request.contents, request.is_temporary)
}

#[tauri::command]
pub async fn update_host_config(
    config: serde_json::Value,
    app_handle: AppHandle,
) -> Result<()> {
    // TODO: Update host-specific configuration (shortcuts, etc.)
    log::info!("Host config update requested: {:?}", config);
    
    // Emit event to notify frontend of config changes
    app_handle.emit("config_changed", &config)
        .map_err(|e| crate::error::ExileError::System(format!("Failed to emit event: {}", e)))?;
    
    Ok(())
}

// System information commands
#[tauri::command]
pub async fn get_system_info() -> Result<SystemInfo> {
    let platform = std::env::consts::OS.to_string();
    let version = env!("CARGO_PKG_VERSION").to_string();
    
    Ok(SystemInfo {
        platform,
        version,
        is_electron: false, // We're Tauri, not Electron
    })
}

// File operations
#[tauri::command]
pub async fn import_file(request: ImportFileRequest) -> Result<String> {
    // TODO: Implement file import functionality
    log::info!("File import requested: {}", request.file_name);
    
    // For now, just return the file name
    // Later we'll implement proper file handling for game data imports
    Ok(request.file_name)
}

// Network proxy for external API calls
#[tauri::command]
pub async fn proxy_fetch(request: ProxyRequest) -> Result<ProxyResponse> {
    let client = reqwest::Client::builder()
        .user_agent("exile-tools/0.1.0")
        .build()?;

    let method = request.options
        .as_ref()
        .and_then(|opts| opts.get("method"))
        .and_then(|m| m.as_str());

    let mut req_builder = match method {
        Some("GET") | None => client.get(&request.url),
        Some("POST") => client.post(&request.url),
        Some("PUT") => client.put(&request.url),
        Some("DELETE") => client.delete(&request.url),
        Some(method) => {
            return Err(crate::error::ExileError::Network(
                format!("Unsupported HTTP method: {}", method)
            ));
        }
    };

    // Add headers if provided
    if let Some(options) = &request.options {
        if let Some(headers) = options.get("headers").and_then(|h| h.as_object()) {
            for (key, value) in headers {
                if let Some(value_str) = value.as_str() {
                    req_builder = req_builder.header(key, value_str);
                }
            }
        }

        // Add body if provided
        if let Some(body) = options.get("body").and_then(|b| b.as_str()) {
            req_builder = req_builder.body(body.to_string());
        }
    }

    let response = req_builder.send().await?;
    let status = response.status().as_u16();
    
    // Convert headers
    let headers: std::collections::HashMap<String, String> = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.to_string(),
                value.to_str().unwrap_or("").to_string(),
            )
        })
        .collect();

    let body = response.text().await?;

    Ok(ProxyResponse {
        status,
        headers,
        body,
    })
}

// Logging command for frontend
#[tauri::command]
pub async fn log_message(level: String, message: String) -> Result<()> {
    match level.as_str() {
        "error" => log::error!("[Frontend] {}", message),
        "warn" => log::warn!("[Frontend] {}", message),
        "info" => log::info!("[Frontend] {}", message),
        "debug" => log::debug!("[Frontend] {}", message),
        _ => log::info!("[Frontend] {}", message),
    }
    Ok(())
}