use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub const MAX_SOUND_DURATION_SECS: u64 = 3600;

const DEFAULT_SOUND: &str =
    "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";

/// Base color for countdown digits; urgency colors (yellow at 10s, red at 5s) override.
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorsConfig {
    pub theme: ColorTheme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertConfig {
    pub sound_enabled: bool,
    pub sound_file: String,
    pub sound_duration_secs: u64,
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

impl Config {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var("HOME").unwrap_or_default())
            })
            .join("wtimer")
            .join("config.toml")
    }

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

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("could not create config directory: {e}"))?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("could not serialize config: {e}"))?;
        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .write(true).create(true).truncate(true)
                .mode(0o600)
                .open(&path)
                .and_then(|mut f| f.write_all(content.as_bytes()))
                .map_err(|e| format!("could not write config: {e}"))?;
        }
        #[cfg(not(unix))]
        fs::write(&path, content)
            .map_err(|e| format!("could not write config: {e}"))?;
        Ok(())
    }

    pub fn apply_set(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "color" | "colors.theme" => {
                self.colors.theme = ColorTheme::from_str(value)?;
            }
            "sound-enabled" | "alert.sound-enabled" | "alert.sound_enabled" => {
                self.alert.sound_enabled = parse_bool(value)?;
            }
            "sound-file" | "alert.sound-file" | "alert.sound_file" => {
                validate_sound_file(value)?;
                self.alert.sound_file = value.to_string();
            }
            "sound-duration" | "alert.sound-duration" | "alert.sound_duration_secs" => {
                let secs = value
                    .parse::<u64>()
                    .map_err(|_| format!("'{value}' is not a valid number of seconds"))?;
                if secs > MAX_SOUND_DURATION_SECS {
                    return Err(format!(
                        "sound-duration must be at most {MAX_SOUND_DURATION_SECS} seconds"
                    ));
                }
                self.alert.sound_duration_secs = secs;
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

fn validate_sound_file(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("sound-file path cannot be empty".into());
    }
    if path.contains('\0') {
        return Err("sound-file path contains an invalid null byte".into());
    }
    let allowed_exts = ["oga", "ogg", "wav", "mp3", "flac"];
    let has_valid_ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| allowed_exts.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false);
    if !has_valid_ext {
        return Err(format!(
            "sound-file must have a supported extension: {}",
            allowed_exts.join(", ")
        ));
    }
    Ok(())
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
