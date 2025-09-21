use std::path::PathBuf;
use std::fs;
use tracing::Level;
use tracing_subscriber::{
    EnvFilter, fmt, prelude::*,
    fmt::format::FmtSpan,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::error::{ExileError, Result};

/// Configuration for the logging system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: LogLevel,
    pub enable_file_logging: bool,
    pub enable_console_logging: bool,
    pub log_directory: Option<PathBuf>,
    pub max_log_files: u32,
    pub enable_json_format: bool,
    pub enable_span_events: bool,
    pub filter_modules: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl From<LogLevel> for Level {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Error => Level::ERROR,
            LogLevel::Warn => Level::WARN,
            LogLevel::Info => Level::INFO,
            LogLevel::Debug => Level::DEBUG,
            LogLevel::Trace => Level::TRACE,
        }
    }
}

impl From<LogLevel> for log::LevelFilter {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Error => log::LevelFilter::Error,
            LogLevel::Warn => log::LevelFilter::Warn,
            LogLevel::Info => log::LevelFilter::Info,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Trace => log::LevelFilter::Trace,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: if cfg!(debug_assertions) { LogLevel::Debug } else { LogLevel::Info },
            enable_file_logging: true,
            enable_console_logging: cfg!(debug_assertions), // Only console in dev mode
            log_directory: None, // Will use user-friendly directory
            max_log_files: 5, // Keep fewer files for end users
            enable_json_format: false, // Human readable for users
            enable_span_events: false, // Keep logs clean for users
            filter_modules: vec![
                "exile_tools".to_string(),
                "app_lib".to_string(),
            ],
        }
    }
}

/// Manages structured logging and error reporting
pub struct LoggingManager {
    config: LoggingConfig,
    log_directory: PathBuf,
    app_handle: Option<AppHandle>,
}

impl LoggingManager {
    pub fn new(config: LoggingConfig) -> Result<Self> {
        let log_directory = match &config.log_directory {
            Some(path) => path.clone(),
            None => {
                // For gaming tools, put logs somewhere easily accessible
                if cfg!(debug_assertions) {
                    // Development: logs next to executable
                    std::env::current_exe()
                        .unwrap_or_else(|_| PathBuf::from("."))
                        .parent()
                        .unwrap_or_else(|| std::path::Path::new("."))
                        .join("logs")
                } else {
                    // Production: user documents or app directory for easy access
                    dirs::document_dir()
                        .or_else(|| dirs::home_dir())
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join("exile-tools")
                        .join("logs")
                }
            }
        };

        // Ensure log directory exists
        if !log_directory.exists() {
            fs::create_dir_all(&log_directory)
                .map_err(|e| ExileError::Io(format!("Failed to create log directory: {}", e)))?;
        }

        Ok(Self {
            config,
            log_directory,
            app_handle: None,
        })
    }

    pub fn set_app_handle(&mut self, app_handle: AppHandle) {
        self.app_handle = Some(app_handle);
    }

    /// Initialize simple but effective logging
    pub fn initialize(&self) -> Result<()> {
        let filter = self.create_env_filter()?;

        // Simple approach: use standard fmt subscriber with file output
        if self.config.enable_file_logging {
            // Create log file path
            let log_file = self.log_directory.join("exile-tools.log");
            
            // Simple file-based logging that's easy to access
            let file_appender = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_file)
                .map_err(|e| ExileError::Io(format!("Failed to open log file: {}", e)))?;

            let subscriber = tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_target(true)
                .with_thread_ids(cfg!(debug_assertions))
                .with_file(cfg!(debug_assertions))
                .with_line_number(cfg!(debug_assertions))
                .with_writer(file_appender)
                .with_ansi(false)
                .finish();

            tracing::subscriber::set_global_default(subscriber)
                .map_err(|e| ExileError::System(format!("Failed to set global subscriber: {}", e)))?;
        } else {
            // Console only for development
            let subscriber = tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_target(true)
                .finish();

            tracing::subscriber::set_global_default(subscriber)
                .map_err(|e| ExileError::System(format!("Failed to set global subscriber: {}", e)))?;
        }

        tracing::info!(
            log_directory = %self.log_directory.display(),
            "Structured logging initialized - logs accessible at: {}",
            self.log_directory.display()
        );
        
        self.log_system_info();
        Ok(())
    }

    fn create_env_filter(&self) -> Result<EnvFilter> {
        let base_level = Level::from(self.config.level.clone()).as_str();
        
        // Build filter string
        let mut filter_string = String::new();
        
        if self.config.filter_modules.is_empty() {
            filter_string = base_level.to_string();
        } else {
            for (i, module) in self.config.filter_modules.iter().enumerate() {
                if i > 0 {
                    filter_string.push(',');
                }
                filter_string.push_str(&format!("{}={}", module, base_level));
            }
        }

        // Allow environment override
        EnvFilter::try_new(&filter_string)
            .or_else(|_| EnvFilter::try_from_default_env())
            .or_else(|_| EnvFilter::try_new("info"))
            .map_err(|e| ExileError::System(format!("Failed to create log filter: {}", e)))
    }

    fn log_system_info(&self) {
        tracing::info!(
            version = env!("CARGO_PKG_VERSION"),
            commit = option_env!("GIT_HASH").unwrap_or("unknown"),
            target = std::env::consts::OS,
            arch = std::env::consts::ARCH,
            "Exile Tools started"
        );

        tracing::debug!(
            log_directory = %self.log_directory.display(),
            file_logging = self.config.enable_file_logging,
            console_logging = self.config.enable_console_logging,
            level = ?self.config.level,
            "Logging configuration"
        );
    }

    /// Clean up old log files
    pub fn cleanup_old_logs(&self) -> Result<()> {
        let entries = fs::read_dir(&self.log_directory)
            .map_err(|e| ExileError::Io(format!("Failed to read log directory: {}", e)))?;

        let mut log_files: Vec<_> = entries
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.path().extension()
                    .and_then(|ext| ext.to_str())
                    .map_or(false, |ext| ext == "log")
            })
            .collect();

        // Sort by modification time (newest first)
        log_files.sort_by_key(|entry| {
            entry.metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
        });
        log_files.reverse();

        // Remove excess files
        if log_files.len() > self.config.max_log_files as usize {
            for file_to_remove in &log_files[self.config.max_log_files as usize..] {
                if let Err(e) = fs::remove_file(file_to_remove.path()) {
                    tracing::warn!("Failed to remove old log file: {}", e);
                }
            }
            tracing::info!("Cleaned up {} old log files", log_files.len() - self.config.max_log_files as usize);
        }

        Ok(())
    }

    /// Get log file information
    pub fn get_log_info(&self) -> Result<LogInfo> {
        let mut total_size = 0u64;
        let mut file_count = 0usize;

        if self.log_directory.exists() {
            let entries = fs::read_dir(&self.log_directory)?;
            for entry in entries {
                if let Ok(entry) = entry {
                    if let Ok(metadata) = entry.metadata() {
                        if metadata.is_file() {
                            total_size += metadata.len();
                            file_count += 1;
                        }
                    }
                }
            }
        }

        Ok(LogInfo {
            log_directory: self.log_directory.clone(),
            total_size_bytes: total_size,
            file_count,
            current_level: self.config.level.clone(),
        })
    }

    /// Send log entry to frontend
    pub fn emit_log_to_frontend(&self, level: LogLevel, message: &str, module: Option<&str>) {
        if let Some(ref app) = self.app_handle {
            let log_entry = LogEntry {
                timestamp: chrono::Utc::now(),
                level,
                message: message.to_string(),
                module: module.map(|s| s.to_string()),
                target: std::thread::current().name().map(|s| s.to_string()),
            };

            if let Err(e) = app.emit("log_entry", &log_entry) {
                // Use regular log to avoid infinite recursion
                log::error!("Failed to emit log entry to frontend: {}", e);
            }
        }
    }
}

/// Information about the logging system
#[derive(Debug, Serialize, Deserialize)]
pub struct LogInfo {
    pub log_directory: PathBuf,
    pub total_size_bytes: u64,
    pub file_count: usize,
    pub current_level: LogLevel,
}

/// Log entry for frontend
#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub level: LogLevel,
    pub message: String,
    pub module: Option<String>,
    pub target: Option<String>,
}

/// Enhanced error context for better debugging
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorContext {
    pub error_id: String,
    pub error_type: String,
    pub message: String,
    pub user_message: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub module: String,
    pub additional_info: std::collections::HashMap<String, serde_json::Value>,
}

impl ErrorContext {
    pub fn new(error: &ExileError, module: &str) -> Self {
        let error_id = uuid::Uuid::new_v4().to_string();
        let error_type = match error {
            ExileError::Config(_) => "Configuration",
            ExileError::Io(_) => "File System",
            ExileError::Json(_) => "Data Parsing",
            ExileError::Network(_) => "Network",
            ExileError::System(_) => "System",
            ExileError::Parse(_) => "Item Parsing",
        };

        let user_message = Self::create_user_friendly_message(error);

        Self {
            error_id,
            error_type: error_type.to_string(),
            message: error.to_string(),
            user_message,
            timestamp: chrono::Utc::now(),
            module: module.to_string(),
            additional_info: std::collections::HashMap::new(),
        }
    }

    fn create_user_friendly_message(error: &ExileError) -> String {
        match error {
            ExileError::Config(msg) => {
                if msg.contains("parse") || msg.contains("JSON") {
                    "Your configuration file appears to be corrupted. It will be reset to defaults.".to_string()
                } else if msg.contains("permission") || msg.contains("access") {
                    "Unable to access the configuration directory. Please check file permissions.".to_string()
                } else {
                    "There was an issue with your settings. They may be reset to defaults.".to_string()
                }
            }
            ExileError::Network(msg) => {
                if msg.contains("timeout") {
                    "The request timed out. Please check your internet connection.".to_string()
                } else if msg.contains("rate limit") {
                    "Too many requests were made. Please wait a moment before trying again.".to_string()
                } else if msg.contains("DNS") || msg.contains("resolve") {
                    "Unable to connect to the server. Please check your internet connection.".to_string()
                } else {
                    "A network error occurred. Please check your internet connection and try again.".to_string()
                }
            }
            ExileError::Parse(msg) => {
                if msg.contains("item") {
                    "The copied item text could not be understood. Please try copying the item again.".to_string()
                } else {
                    "There was an issue parsing the data. Please try again.".to_string()
                }
            }
            ExileError::System(_) => {
                "A system error occurred. Please restart the application if issues persist.".to_string()
            }
            ExileError::Io(_) => {
                "Unable to access a required file or directory. Please check permissions.".to_string()
            }
            ExileError::Json(_) => {
                "Data format error. The application may need to restart.".to_string()
            }
        }
    }

    pub fn add_context<T: Serialize>(mut self, key: &str, value: T) -> Self {
        if let Ok(json_value) = serde_json::to_value(value) {
            self.additional_info.insert(key.to_string(), json_value);
        }
        self
    }

    /// Log this error context with appropriate level
    pub fn log_error(&self) {
        match self.error_type.as_str() {
            "Configuration" | "File System" => {
                tracing::warn!(
                    error_id = %self.error_id,
                    error_type = %self.error_type,
                    module = %self.module,
                    user_message = %self.user_message,
                    additional_info = ?self.additional_info,
                    "{}",
                    self.message
                );
            }
            "Network" => {
                tracing::info!(
                    error_id = %self.error_id,
                    error_type = %self.error_type,
                    module = %self.module,
                    user_message = %self.user_message,
                    additional_info = ?self.additional_info,
                    "{}",
                    self.message
                );
            }
            _ => {
                tracing::error!(
                    error_id = %self.error_id,
                    error_type = %self.error_type,
                    module = %self.module,
                    user_message = %self.user_message,
                    additional_info = ?self.additional_info,
                    "{}",
                    self.message
                );
            }
        }
    }
}

/// Macro for easy error context creation
#[macro_export]
macro_rules! error_context {
    ($error:expr, $module:expr) => {
        crate::logging::ErrorContext::new(&$error, $module)
    };
    ($error:expr, $module:expr, $($key:expr => $value:expr),*) => {
        {
            let mut ctx = crate::logging::ErrorContext::new(&$error, $module);
            $(
                ctx = ctx.add_context($key, $value);
            )*
            ctx
        }
    };
}

/// Macro for logging errors with context to frontend
#[macro_export]
macro_rules! log_error_to_frontend {
    ($app:expr, $error:expr, $module:expr) => {
        {
            let ctx = error_context!($error, $module);
            ctx.log_error();
            
            if let Err(e) = $app.emit("error_occurred", &ctx) {
                tracing::error!("Failed to emit error to frontend: {}", e);
            }
        }
    };
    ($app:expr, $error:expr, $module:expr, $($key:expr => $value:expr),*) => {
        {
            let ctx = error_context!($error, $module, $($key => $value),*);
            ctx.log_error();
            
            if let Err(e) = $app.emit("error_occurred", &ctx) {
                tracing::error!("Failed to emit error to frontend: {}", e);
            }
        }
    };
}

// Tauri command implementations
#[tauri::command]
pub async fn get_log_info(
    logging_state: tauri::State<'_, std::sync::Arc<std::sync::RwLock<LoggingManager>>>,
) -> Result<LogInfo> {
    let manager = logging_state.read()
        .map_err(|e| ExileError::System(format!("Failed to acquire logging manager lock: {}", e)))?;
    manager.get_log_info()
}

#[tauri::command]
pub async fn cleanup_old_logs(
    logging_state: tauri::State<'_, std::sync::Arc<std::sync::RwLock<LoggingManager>>>,
) -> Result<()> {
    let manager = logging_state.read()
        .map_err(|e| ExileError::System(format!("Failed to acquire logging manager lock: {}", e)))?;
    manager.cleanup_old_logs()
}

#[tauri::command]
pub async fn set_log_level(
    level: LogLevel,
    logging_state: tauri::State<'_, std::sync::Arc<std::sync::RwLock<LoggingManager>>>,
) -> Result<()> {
    let mut manager = logging_state.write()
        .map_err(|e| ExileError::System(format!("Failed to acquire logging manager lock: {}", e)))?;
    
    manager.config.level = level.clone();
    tracing::info!("Log level changed to {:?}", level);
    
    Ok(())
}

#[tauri::command]
pub async fn export_logs(
    output_path: String,
    logging_state: tauri::State<'_, std::sync::Arc<std::sync::RwLock<LoggingManager>>>,
) -> Result<String> {
    let manager = logging_state.read()
        .map_err(|e| ExileError::System(format!("Failed to acquire logging manager lock: {}", e)))?;

    let output_path = PathBuf::from(output_path);
    let mut combined_logs = String::new();

    // Read all log files and combine them
    let entries = fs::read_dir(&manager.log_directory)?;
    for entry in entries {
        if let Ok(entry) = entry {
            if let Some(extension) = entry.path().extension() {
                if extension == "log" {
                    if let Ok(content) = fs::read_to_string(entry.path()) {
                        combined_logs.push_str(&format!("=== {} ===\n", entry.path().display()));
                        combined_logs.push_str(&content);
                        combined_logs.push_str("\n\n");
                    }
                }
            }
        }
    }

    fs::write(&output_path, combined_logs)?;
    tracing::info!("Logs exported to {}", output_path.display());

    Ok(output_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_log_directory(
    logging_state: tauri::State<'_, std::sync::Arc<std::sync::RwLock<LoggingManager>>>,
) -> Result<String> {
    let manager = logging_state.read()
        .map_err(|e| ExileError::System(format!("Failed to acquire logging manager lock: {}", e)))?;

    let log_dir = &manager.log_directory;

    // Open the directory in the system file manager
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(log_dir)
            .spawn()
            .map_err(|e| ExileError::System(format!("Failed to open log directory: {}", e)))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(log_dir)
            .spawn()
            .map_err(|e| ExileError::System(format!("Failed to open log directory: {}", e)))?;
    }

    #[cfg(target_os = "linux")]
    {
        // Try common file managers
        let file_managers = ["xdg-open", "nautilus", "dolphin", "thunar", "pcmanfm"];
        let mut opened = false;
        
        for fm in &file_managers {
            if std::process::Command::new(fm)
                .arg(log_dir)
                .spawn()
                .is_ok()
            {
                opened = true;
                break;
            }
        }
        
        if !opened {
            tracing::warn!("Could not find a file manager to open log directory");
        }
    }

    Ok(log_dir.to_string_lossy().to_string())
}

// Performance and debugging utilities
pub struct PerformanceTracker {
    start_time: std::time::Instant,
    operation: String,
}

impl PerformanceTracker {
    pub fn new(operation: impl Into<String>) -> Self {
        let operation = operation.into();
        tracing::debug!("Starting operation: {}", operation);
        
        Self {
            start_time: std::time::Instant::now(),
            operation,
        }
    }

    pub fn checkpoint(&self, checkpoint_name: &str) {
        let elapsed = self.start_time.elapsed();
        tracing::debug!(
            operation = %self.operation,
            checkpoint = checkpoint_name,
            elapsed_ms = elapsed.as_millis(),
            "Performance checkpoint"
        );
    }

    pub fn finish(self) {
        let elapsed = self.start_time.elapsed();
        if elapsed.as_millis() > 100 {
            tracing::warn!(
                operation = %self.operation,
                elapsed_ms = elapsed.as_millis(),
                "Slow operation detected"
            );
        } else {
            tracing::debug!(
                operation = %self.operation,
                elapsed_ms = elapsed.as_millis(),
                "Operation completed"
            );
        }
    }
}

/// Macro for easy performance tracking
#[macro_export]
macro_rules! track_performance {
    ($operation:expr, $block:block) => {
        {
            let _tracker = crate::logging::PerformanceTracker::new($operation);
            let result = $block;
            _tracker.finish();
            result
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logging_config_default() {
        let config = LoggingConfig::default();
        assert!(config.enable_file_logging);
        assert!(config.enable_console_logging);
        assert_eq!(config.max_log_files, 10);
    }

    #[test]
    fn test_error_context_creation() {
        let error = ExileError::Config("Test error".to_string());
        let context = ErrorContext::new(&error, "test_module");
        
        assert_eq!(context.error_type, "Configuration");
        assert_eq!(context.module, "test_module");
        assert!(!context.user_message.is_empty());
        assert!(!context.error_id.is_empty());
    }

    #[test]
    fn test_user_friendly_messages() {
        let network_error = ExileError::Network("timeout".to_string());
        let context = ErrorContext::new(&network_error, "test");
        assert!(context.user_message.contains("timed out"));

        let config_error = ExileError::Config("JSON parse error".to_string());
        let context = ErrorContext::new(&config_error, "test");
        assert!(context.user_message.contains("configuration file"));
    }

    #[test]
    fn test_performance_tracker() {
        let tracker = PerformanceTracker::new("test_operation");
        std::thread::sleep(std::time::Duration::from_millis(1));
        tracker.checkpoint("middle");
        tracker.finish();
    }
}