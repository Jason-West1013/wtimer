use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const DEFAULT_SOUND: &str =
    "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";

// ─── Color theme ─────────────────────────────────────────────────────────────

/// The base color used for the countdown digits in normal (non-urgent) state.
/// The last-10s yellow and last-5s red urgency colors always override this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorTheme {
    #[default]
    White,
    Green,
    Blue,
    Cyan,
    Magenta,
    Yellow,
}

impl ColorTheme {
    pub const ALL: &'static [ColorTheme] = &[
        ColorTheme::White,
        ColorTheme::Green,
        ColorTheme::Blue,
        ColorTheme::Cyan,
        ColorTheme::Magenta,
        ColorTheme::Yellow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ColorTheme::White => "White",
            ColorTheme::Green => "Green",
            ColorTheme::Blue => "Blue",
            ColorTheme::Cyan => "Cyan",
            ColorTheme::Magenta => "Magenta",
            ColorTheme::Yellow => "Yellow",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let i = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn to_ratatui_color(self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            ColorTheme::White => Color::White,
            ColorTheme::Green => Color::Green,
            ColorTheme::Blue => Color::Blue,
            ColorTheme::Cyan => Color::Cyan,
            ColorTheme::Magenta => Color::Magenta,
            ColorTheme::Yellow => Color::Yellow,
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "white" => Ok(Self::White),
            "green" => Ok(Self::Green),
            "blue" => Ok(Self::Blue),
            "cyan" => Ok(Self::Cyan),
            "magenta" | "pink" => Ok(Self::Magenta),
            "yellow" => Ok(Self::Yellow),
            _ => Err(format!(
                "Unknown color '{s}'. Valid: white, green, blue, cyan, magenta, yellow"
            )),
        }
    }
}

// ─── Config sections ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorsConfig {
    /// Base digit color when time is not in the urgency zone.
    pub theme: ColorTheme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertConfig {
    /// Whether to play a sound when the timer finishes.
    pub sound_enabled: bool,
    /// Path to the sound file to play.
    pub sound_file: String,
    /// How many seconds to keep the alarm sound looping before stopping.
    pub sound_duration_secs: u64,
    /// Whether to send a desktop notification when the timer finishes.
    pub notification_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub colors: ColorsConfig,
    pub alert: AlertConfig,
}

impl Default for ColorsConfig {
    fn default() -> Self {
        Self {
            theme: ColorTheme::White,
        }
    }
}

impl Default for AlertConfig {
    fn default() -> Self {
        Self {
            sound_enabled: true,
            sound_file: DEFAULT_SOUND.to_string(),
            sound_duration_secs: 10,
            notification_enabled: true,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            colors: ColorsConfig::default(),
            alert: AlertConfig::default(),
        }
    }
}

// ─── Load / save ─────────────────────────────────────────────────────────────

impl Config {
    /// Returns `~/.config/wtimer/config.toml` (respects `$XDG_CONFIG_HOME`).
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var("HOME").unwrap_or_default())
            })
            .join("wtimer")
            .join("config.toml")
    }

    /// Load config from disk; falls back to defaults on any error.
    pub fn load() -> Self {
        let path = Self::config_path();
        if !path.exists() {
            return Self::default();
        }
        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("warn: could not read config ({path:?}): {e}");
                return Self::default();
            }
        };
        match toml::from_str(&content) {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("warn: could not parse config: {e}");
                Self::default()
            }
        }
    }

    /// Serialize and write config to disk, creating the directory if needed.
    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("could not create config directory: {e}"))?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("could not serialize config: {e}"))?;
        fs::write(&path, content)
            .map_err(|e| format!("could not write config: {e}"))?;
        Ok(())
    }

    /// Apply a `key value` pair from the CLI (`wtimer config set <key> <value>`).
    pub fn apply_set(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "color" | "colors.theme" => {
                self.colors.theme = ColorTheme::from_str(value)?;
            }
            "sound-enabled" | "alert.sound-enabled" | "alert.sound_enabled" => {
                self.alert.sound_enabled = parse_bool(value)?;
            }
            "sound-file" | "alert.sound-file" | "alert.sound_file" => {
                self.alert.sound_file = value.to_string();
            }
            "sound-duration" | "alert.sound-duration" | "alert.sound_duration_secs" => {
                self.alert.sound_duration_secs = value
                    .parse::<u64>()
                    .map_err(|_| format!("'{value}' is not a valid number of seconds"))?;
            }
            "notification-enabled"
            | "notify-enabled"
            | "alert.notification-enabled"
            | "alert.notification_enabled" => {
                self.alert.notification_enabled = parse_bool(value)?;
            }
            _ => {
                return Err(format!(
                    "Unknown config key '{key}'.\n\
                     Valid keys: color, sound-enabled, sound-file, \
                     sound-duration, notification-enabled"
                ));
            }
        }
        Ok(())
    }
}

fn parse_bool(s: &str) -> Result<bool, String> {
    match s.to_lowercase().as_str() {
        "true" | "yes" | "on" | "1" | "enabled" => Ok(true),
        "false" | "no" | "off" | "0" | "disabled" => Ok(false),
        _ => Err(format!(
            "'{s}' is not a valid boolean. Use true/false, yes/no, on/off"
        )),
    }
}
