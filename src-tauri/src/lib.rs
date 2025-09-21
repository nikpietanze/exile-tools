mod commands;
mod config;
mod error;

use std::sync::Mutex;
use tauri::Manager;
use crate::config::ConfigManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Initialize logging
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Debug)
                        .build(),
                )?;
            } else {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Initialize config manager
            let config_manager = ConfigManager::new()
                .map_err(|e| format!("Failed to initialize config manager: {}", e))?;
            
            app.manage(Mutex::new(config_manager));

            log::info!("Exile Tools backend initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::update_host_config,
            commands::get_system_info,
            commands::import_file,
            commands::proxy_fetch,
            commands::log_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
