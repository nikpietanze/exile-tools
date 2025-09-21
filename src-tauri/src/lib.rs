mod clipboard;
mod commands;
mod config;
mod error;
mod http;
mod logging;
mod system;
mod types;

use std::sync::{Arc, Mutex};
use parking_lot::RwLock;
use tauri::Manager;
use crate::config::ConfigManager;
use crate::clipboard::{ClipboardMonitor, ClipboardConfig};
use crate::http::{HttpClient, HttpConfig, PoEApiClient};
use crate::logging::{LoggingManager, LoggingConfig};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Initialize enhanced logging system
            let logging_config = LoggingConfig::default();
            match LoggingManager::new(logging_config) {
                Ok(mut logging_manager) => {
                    // Initialize structured logging
                    if let Err(e) = logging_manager.initialize() {
                        eprintln!("Failed to initialize structured logging: {}", e);
                        // Fall back to basic logging
                        app.handle().plugin(
                            tauri_plugin_log::Builder::default()
                                .level(log::LevelFilter::Info)
                                .build(),
                        )?;
                    } else {
                        logging_manager.set_app_handle(app.handle().clone());
                        app.manage(Arc::new(std::sync::RwLock::new(logging_manager)));
                        
                        // Also keep basic logging for compatibility
                        app.handle().plugin(
                            tauri_plugin_log::Builder::default()
                                .level(log::LevelFilter::Info)
                                .build(),
                        )?;
                    }
                }
                Err(e) => {
                    eprintln!("Failed to create logging manager: {}", e);
                    // Fall back to basic logging
                    app.handle().plugin(
                        tauri_plugin_log::Builder::default()
                            .level(log::LevelFilter::Info)
                            .build(),
                    )?;
                }
            }

            // Initialize config manager
            let config_manager = ConfigManager::new()
                .map_err(|e| format!("Failed to initialize config manager: {}", e))?;
            
            app.manage(Mutex::new(config_manager));

            // Initialize clipboard monitor
            let clipboard_config = ClipboardConfig::default();
            match ClipboardMonitor::new(clipboard_config) {
                Ok(mut monitor) => {
                    monitor.set_app_handle(app.handle().clone());
                    app.manage(Arc::new(RwLock::new(Some(monitor))));
                    log::info!("Clipboard monitor initialized");
                }
                Err(e) => {
                    log::error!("Failed to initialize clipboard monitor: {}", e);
                    // Initialize with None to prevent crashes
                    app.manage(Arc::new(RwLock::new(None::<ClipboardMonitor>)));
                }
            }

            // Initialize HTTP client
            let http_config = HttpConfig::default();
            match HttpClient::new(http_config) {
                Ok(http_client) => {
                    let http_client_arc = Arc::new(http_client);
                    let poe_api_client = Arc::new(PoEApiClient::new(Arc::clone(&http_client_arc)));
                    
                    app.manage(http_client_arc);
                    app.manage(poe_api_client);
                    log::info!("HTTP client and PoE API client initialized");
                }
                Err(e) => {
                    log::error!("Failed to initialize HTTP client: {}", e);
                    return Err(format!("HTTP client initialization failed: {}", e).into());
                }
            }

            // Detect system capabilities
            let system_info = system::SystemInfo::detect();
            log::info!("System detection: Wayland={}, X11={}, DE={}", 
                system_info.is_wayland, 
                system_info.is_x11, 
                system_info.desktop_environment
            );

            if system_info.requires_fallback_mode() {
                log::warn!("Running in fallback mode due to Wayland/compositor limitations");
            }

            // Handle Wayland/X11 backend selection intelligently
            if system_info.is_wayland && system_info.desktop_environment == "hyprland" {
                // For Hyprland, prefer Wayland but set compatibility vars
                if std::env::var("GDK_BACKEND").is_err() {
                    // Set Wayland-specific environment variables for better compatibility
                    std::env::set_var("WAYLAND_DISPLAY", std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-1".to_string()));
                    std::env::set_var("QT_QPA_PLATFORM", "wayland");
                    std::env::set_var("GDK_BACKEND", "wayland");
                    
                    // Fix common Hyprland graphics issues
                    if std::env::var("WEBKIT_DISABLE_DMABUF_RENDERER").is_err() {
                        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
                        log::info!("Disabled DMA-BUF renderer for better Hyprland compatibility");
                    }
                    
                    log::info!("Running on Hyprland - using native Wayland backend");
                }
            } else if system_info.is_wayland && !system_info.can_use_overlay() {
                // For other Wayland compositors, prefer X11 for better compatibility
                std::env::set_var("GDK_BACKEND", "x11");
                std::env::set_var("QT_QPA_PLATFORM", "xcb");
                log::info!("Set X11 backend for better Wayland compositor compatibility");
            }

            log::info!("Exile Tools backend initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::get_typed_config,
            commands::save_config,
            commands::save_typed_config,
            commands::validate_config_directory,
            commands::backup_config,
            commands::get_config_info,
            commands::update_host_config,
            commands::get_system_info,
            commands::import_file,
            commands::proxy_fetch,
            commands::log_message,
            system::get_system_detection,
            system::can_use_overlay,
            clipboard::start_clipboard_monitoring,
            clipboard::stop_clipboard_monitoring,
            clipboard::get_clipboard_status,
            clipboard::restore_clipboard,
            http::http_get,
            http::http_post_json,
            http::get_cache_stats,
            http::cleanup_http_cache,
            http::get_rate_limit_status,
            http::fetch_ninja_prices,
            http::search_trade,
            http::fetch_trade_listings,
            logging::get_log_info,
            logging::cleanup_old_logs,
            logging::set_log_level,
            logging::export_logs,
            logging::open_log_directory,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
