use crate::error::Result;
use std::env;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub is_wayland: bool,
    pub is_x11: bool,
    pub desktop_environment: String,
    pub compositor: Option<String>,
}

impl SystemInfo {
    pub fn detect() -> Self {
        let wayland_display = env::var("WAYLAND_DISPLAY").is_ok();
        let xdg_session_type = env::var("XDG_SESSION_TYPE")
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        
        let is_wayland = wayland_display || xdg_session_type == "wayland";
        let is_x11 = env::var("DISPLAY").is_ok() || xdg_session_type == "x11";

        let desktop_environment = env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| env::var("DESKTOP_SESSION"))
            .unwrap_or_else(|_| "unknown".to_string())
            .to_lowercase();

        let compositor = if is_wayland {
            env::var("XDG_CURRENT_DESKTOP")
                .or_else(|_| env::var("WAYLAND_COMPOSITOR"))
                .ok()
        } else {
            None
        };

        Self {
            is_wayland,
            is_x11,
            desktop_environment,
            compositor,
        }
    }

    pub fn can_use_overlay(&self) -> bool {
        match self.desktop_environment.as_str() {
            "hyprland" => {
                // Hyprland has excellent overlay support via layer-shell
                self.is_wayland
            }
            "sway" => {
                // Sway also supports layer-shell overlays
                self.is_wayland
            }
            _ => {
                // For other environments, prefer X11 for overlays
                self.is_x11 && !self.is_wayland
            }
        }
    }

    pub fn requires_fallback_mode(&self) -> bool {
        match self.desktop_environment.as_str() {
            "hyprland" | "sway" => {
                // Modern tiling WMs with layer-shell support don't need fallback
                false
            }
            _ => {
                // Use fallback mode for other Wayland compositors or unknown environments
                (self.is_wayland && !self.is_x11) || (!self.is_x11 && !self.is_wayland)
            }
        }
    }

    pub fn get_recommended_config(&self) -> WindowConfig {
        if self.requires_fallback_mode() {
            WindowConfig::fallback_mode()
        } else {
            WindowConfig::overlay_mode()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {
    pub transparent: bool,
    pub decorations: bool,
    pub always_on_top: bool,
    pub skip_taskbar: bool,
    pub fullscreen: bool,
    pub resizable: bool,
}

impl WindowConfig {
    pub fn overlay_mode() -> Self {
        Self {
            transparent: true,
            decorations: false,
            always_on_top: true,
            skip_taskbar: true,
            fullscreen: false,
            resizable: false,
        }
    }

    pub fn fallback_mode() -> Self {
        Self {
            transparent: false,
            decorations: true,
            always_on_top: false,
            skip_taskbar: false,
            fullscreen: false,
            resizable: true,
        }
    }
}

// Command to get system information
#[tauri::command]
pub async fn get_system_detection() -> Result<SystemInfo> {
    Ok(SystemInfo::detect())
}

// Command to check if overlay mode is supported
#[tauri::command] 
pub async fn can_use_overlay() -> Result<bool> {
    Ok(SystemInfo::detect().can_use_overlay())
}