use serde::{Deserialize, Serialize};

// Core configuration types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub config_version: u32,
    pub league_id: Option<String>,
    pub overlay_key: String,
    pub overlay_background: String,
    pub overlay_background_close: bool,
    pub restore_clipboard: bool,
    pub commands: Vec<Command>,
    pub client_log: Option<String>,
    pub game_config: Option<String>,
    pub window_title: String,
    pub log_keys: bool,
    pub account_name: String,
    pub stash_scroll: bool,
    pub language: Language,
    pub preferred_trade_site: TradeSite,
    pub realm: Realm,
    pub widgets: Vec<Widget>,
    pub font_size: u32,
    pub show_attach_notification: bool,
    pub overlay_always_close: bool,
    pub enable_alphas: bool,
    pub alphas: Vec<serde_json::Value>, // TODO: Define alpha feature types
    pub tips_frequency: TipsFrequency,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Command {
    pub text: String,
    pub hotkey: Option<String>,
    pub send: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    En,
    Ru,
    #[serde(rename = "cmn-Hant")]
    CmnHant,
    Ko,
    Ja,
    De,
    Es,
    Pt,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum TradeSite {
    Default,
    Www,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Realm {
    PcGgg,
    PcGarena,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TipsFrequency {
    Always = 1,
    MoreOften = 2,
    Normal = 3,
    Rarely = 4,
    VeryRarely = 5,
    Never = 6,
}

// Widget system types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    pub wm_id: u32,
    pub wm_type: String,
    pub wm_title: String,
    pub wm_wants: WantState,
    pub wm_zorder: Option<ZOrder>,
    pub wm_flags: Vec<WidgetFlag>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum WantState {
    Show,
    Hide,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ZOrder {
    Number(u32),
    Exclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum WidgetFlag {
    Uninitialized,
    #[serde(rename = "menu::skip")]
    MenuSkip,
    #[serde(rename = "has-browser")]
    HasBrowser,
    #[serde(rename = "invisible-on-blur")]
    InvisibleOnBlur,
    #[serde(rename = "hide-on-blur")]
    HideOnBlur,
    #[serde(rename = "hide-on-focus")]
    HideOnFocus,
    #[serde(rename = "ignore-ui-visibility")]
    IgnoreUiVisibility,
    #[serde(untagged)]
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
    pub pos: String,
    pub x: f64,
    pub y: f64,
}

// Specific widget types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetMenu {
    #[serde(flatten)]
    pub widget: Widget,
    pub anchor: Anchor,
    pub always_show: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceCheckWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub hotkey: Option<String>,
    pub hotkey_hold: String,
    pub hotkey_locked: Option<String>,
    pub show_seller: SellerDisplay,
    pub search_stat_range: u32,
    pub show_rate_limit_state: bool,
    pub api_latency_seconds: f64,
    pub collapse_listings: CollapseMode,
    pub smart_initial_search: bool,
    pub locked_initial_search: bool,
    pub activate_stock_filter: bool,
    pub show_cursor: bool,
    pub request_price_prediction: bool,
    pub builtin_browser: bool,
    pub remember_currency: bool,
    pub default_all_selected: bool,
    pub item_hover_tooltip: TooltipMode,
    pub auto_fill_empty_rune_sockets: Option<String>,
    pub always_show_tier: bool,
    pub open_item_editor_above: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SellerDisplay {
    #[serde(rename = "false")]
    None,
    Account,
    Ign,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CollapseMode {
    Api,
    App,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TooltipMode {
    Off,
    Keybind,
    Always,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StopwatchWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub anchor: Anchor,
    pub toggle_key: Option<String>,
    pub reset_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DelveGridWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub toggle_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImageStripWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub anchor: Anchor,
    pub images: Vec<WidgetImage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WidgetImage {
    pub id: u32,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StashSearchWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub anchor: Anchor,
    pub display_mode: DisplayMode,
    pub entries: Vec<SearchEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    Strings,
    Images,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchEntry {
    pub id: u32,
    pub text: String,
    pub hotkey: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemCheckWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub maps: Vec<String>,
    pub hide_unless_hovered: bool,
    pub chaos_price_threshold: f64,
    pub show_rate_limit_state: bool,
    pub request_price_prediction: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemSearchWidget {
    #[serde(flatten)]
    pub widget: Widget,
    pub entries: Vec<SearchEntry>,
}

// Tauri IPC types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TauriCommand {
    pub name: String,
    pub payload: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TauriEvent {
    pub name: String,
    pub payload: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostState {
    pub version: String,
    pub updater: UpdateInfo,
    pub contents: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub state: UpdateState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateState {
    Initial,
    CheckingForUpdate,
    UpdateAvailable,
    UpdateDownloaded,
}

// System information types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub platform: String,
    pub version: String,
    pub is_electron: bool,
}

// Default implementations
impl Default for Config {
    fn default() -> Self {
        Self {
            config_version: 27,
            league_id: None,
            overlay_key: "Shift + Space".to_string(),
            overlay_background: "rgba(129, 139, 149, 0.15)".to_string(),
            overlay_background_close: true,
            overlay_always_close: false,
            restore_clipboard: false,
            show_attach_notification: true,
            commands: vec![
                Command {
                    text: "/hideout".to_string(),
                    hotkey: Some("F5".to_string()),
                    send: true,
                },
                Command {
                    text: "/exit".to_string(),
                    hotkey: Some("F9".to_string()),
                    send: true,
                },
                Command {
                    text: "@last ty".to_string(),
                    hotkey: Some("F6".to_string()),
                    send: true,
                },
                Command {
                    text: "/remaining".to_string(),
                    hotkey: None,
                    send: true,
                },
            ],
            client_log: None,
            game_config: None,
            window_title: "Path of Exile 2".to_string(),
            log_keys: false,
            account_name: String::new(),
            stash_scroll: true,
            language: Language::En,
            preferred_trade_site: TradeSite::Default,
            realm: Realm::PcGgg,
            widgets: Vec::new(),
            font_size: 16,
            enable_alphas: false,
            alphas: Vec::new(),
            tips_frequency: TipsFrequency::Normal,
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        Language::En
    }
}

impl Default for TradeSite {
    fn default() -> Self {
        TradeSite::Default
    }
}

impl Default for Realm {
    fn default() -> Self {
        Realm::PcGgg
    }
}

impl Default for TipsFrequency {
    fn default() -> Self {
        TipsFrequency::Normal
    }
}

impl Default for WantState {
    fn default() -> Self {
        WantState::Hide
    }
}

impl Default for UpdateState {
    fn default() -> Self {
        UpdateState::Initial
    }
}

// Helper functions for serialization
impl WidgetFlag {
    pub fn custom(value: impl Into<String>) -> Self {
        WidgetFlag::Custom(value.into())
    }
}

// Validation functions
impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if self.config_version == 0 {
            return Err("Config version must be greater than 0".to_string());
        }
        
        if self.overlay_key.is_empty() {
            return Err("Overlay key cannot be empty".to_string());
        }
        
        if self.window_title.is_empty() {
            return Err("Window title cannot be empty".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(config, deserialized);
    }

    #[test]
    fn test_widget_serialization() {
        let widget = Widget {
            wm_id: 1,
            wm_type: "test".to_string(),
            wm_title: "Test Widget".to_string(),
            wm_wants: WantState::Show,
            wm_zorder: Some(ZOrder::Number(10)),
            wm_flags: vec![WidgetFlag::Uninitialized, WidgetFlag::custom("test-flag")],
        };
        
        let json = serde_json::to_string(&widget).unwrap();
        let deserialized: Widget = serde_json::from_str(&json).unwrap();
        assert_eq!(widget, deserialized);
    }

    #[test]
    fn test_config_validation() {
        let mut config = Config::default();
        assert!(config.validate().is_ok());
        
        config.config_version = 0;
        assert!(config.validate().is_err());
        
        config.config_version = 1;
        config.overlay_key = String::new();
        assert!(config.validate().is_err());
    }
}