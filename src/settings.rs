use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum InputMethod {
    Telex = 0,
    Vni = 1,
}

/// Application settings for Gõ Nhanh
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Whether the Vietnamese input method is currently enabled
    pub enabled: bool,
    /// The selected input method (Telex or VNI)
    pub method: InputMethod,
    /// Whether to use modern orthography for tone placement (hoà vs hòa)
    pub modern_tone: bool,
    /// Automatically capitalize the first letter after sentence-ending punctuation
    pub auto_capitalize: bool,
    /// Enable spell checking (not fully implemented in all modes)
    pub spell_check: bool,
    /// Flag to track if this is the first time the application is running
    pub is_first_run: bool,

    // --- Telex specific shortcuts ---
    /// Enable 'w' as 'ư' shortcut at the start of a word
    #[serde(default = "default_true")]
    pub w_as_u_at_start: bool,
    /// Enable bracket shortcuts: ']' -> 'ư', '[' -> 'ơ'
    #[serde(default = "default_true")]
    pub bracket_as_uo: bool,

    // --- System integration ---
    /// Automatically run the application when Windows starts
    #[serde(default)]
    pub run_with_system: bool,
    /// Automatically switch input mode based on the active application
    #[serde(default)]
    pub auto_switch_mode: bool,
    /// Automatically restore English words when a Vietnamese transform seems incorrect
    #[serde(default)]
    pub auto_restore_english: bool,
    /// Show the main control window when the application starts
    #[serde(default)]
    pub show_window_on_start: bool,
    /// Enable debug logging to a local file
    #[serde(default)]
    pub debug_enabled: bool,
}

fn default_true() -> bool { true }

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            method: InputMethod::Telex,
            modern_tone: false,
            auto_capitalize: true,
            spell_check: false,
            is_first_run: true,
            w_as_u_at_start: true,
            bracket_as_uo: true,
            run_with_system: false,
            auto_switch_mode: false,
            auto_restore_english: false,
            show_window_on_start: false,
            debug_enabled: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        if let Some(path) = Self::get_config_path() {
            if path.exists() {
                if let Ok(content) = fs::read_to_string(path) {
                    if let Ok(settings) = serde_json::from_str(&content) {
                        return settings;
                    }
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::get_config_path() {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            if let Ok(content) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, content);
            }
        }
    }

    fn get_config_path() -> Option<PathBuf> {
        if let Some(dirs) = directories::ProjectDirs::from("org", "gonhanh", "GoNhanh") {
            return Some(dirs.config_dir().join("settings.json"));
        }
        None
    }
}
