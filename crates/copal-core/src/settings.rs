//! App settings shared by Copal, Copal Lite and the CLI.
//!
//! Stored as `settings.json` in the user config folder:
//! `~/.config/copal` on Linux (or `$XDG_CONFIG_HOME/copal`), `%APPDATA%\Copal` on Windows.
//! `COPAL_CONFIG_DIR` overrides the folder (used by tests).

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// How the interface looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeStyle {
    /// Calm neutral colors with simple orange outlines.
    #[default]
    Default,
    /// Warm amber colors with crystal borders and glints.
    Art,
}

/// Dark or light colors. Both themes have both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    #[default]
    Dark,
    Light,
}

/// Language of the interface. The console, the CLI and the names of commands stay English.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// The language of the system: Russian for a Russian system, English otherwise.
    #[default]
    Auto,
    En,
    Ru,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeStyle,
    pub mode: ColorMode,
    /// Language of the windows, menus and hints.
    pub language: Language,
    /// Size of the interface, 1 = normal.
    pub ui_scale: f32,
    /// Size of the move / rotate / scale handles in the 3D view, 1 = normal.
    pub gizmo_size: f32,
    /// Which side windows of the apps are open (they fold away like tool windows in an IDE).
    pub panels: Panels,
    /// Keyboard shortcuts the user changed: action → keys, like `"orient": "Ctrl+Shift+O"`.
    /// Several keys are separated by commas; an empty string turns the action's keys off.
    /// Actions not listed keep their default keys.
    pub keys: std::collections::BTreeMap<String, String>,

    // ---- 3D view
    /// Draw the grid on the plate.
    pub show_grid: bool,
    /// Draw the box of the build volume.
    pub show_build_volume: bool,
    /// Color the faces that need supports.
    pub show_overhangs: bool,
    /// Seen from below, the plate hides models and supports: only the outline of the base of
    /// the supports is drawn on it.
    pub outline_below_plate: bool,
    /// How fast the view turns with the mouse, 1 = normal.
    pub orbit_speed: f32,
    /// Turn the view the other way round.
    pub invert_orbit: bool,
    /// Zoom out with the wheel up instead of in.
    pub invert_zoom: bool,

    // ---- Prepare
    /// Support level a new project starts with.
    pub default_support_level: copal_presets::SupportLevel,
    /// Look for islands without support every time supports are added.
    pub check_islands_after_supports: bool,

    // ---- Files
    /// Save a copy of the unsaved project every so many minutes (0 = never).
    pub autosave_minutes: u32,
    /// Start file dialogs in the folder that was used last.
    pub remember_last_folder: bool,
    /// That folder (empty until a dialog was used).
    pub last_folder: String,
    /// Ask before an export overwrites a file.
    pub export_ask_overwrite: bool,

    // ---- Print history
    /// How many exports the print history keeps (0 = all).
    pub history_limit: u32,

    // ---- Slicing
    /// Threads used for slicing and other heavy work (0 = all). Applies from the next start.
    pub slice_threads: u32,

    // ---- Console
    /// How many lines the console keeps.
    pub console_lines: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Panels {
    pub tools: bool,
    pub settings: bool,
    pub console: bool,
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            tools: true,
            settings: true,
            console: true,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeStyle::Default,
            mode: ColorMode::Dark,
            language: Language::Auto,
            ui_scale: 1.0,
            gizmo_size: 1.0,
            panels: Panels::default(),
            keys: Default::default(),
            show_grid: true,
            show_build_volume: true,
            show_overhangs: false,
            outline_below_plate: true,
            orbit_speed: 1.0,
            invert_orbit: false,
            invert_zoom: false,
            default_support_level: copal_presets::SupportLevel::default(),
            check_islands_after_supports: true,
            autosave_minutes: 5,
            remember_last_folder: true,
            last_folder: String::new(),
            export_ask_overwrite: true,
            history_limit: 200,
            slice_threads: 0,
            console_lines: 1000,
        }
    }
}

/// Smallest and biggest gizmo size.
pub const GIZMO_SIZES: (f32, f32) = (0.4, 3.0);

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("unknown setting `{0}` (run `settings` to see them all)")]
    UnknownKey(String),
    #[error("`{key}` can be {allowed}, not `{value}`")]
    BadValue {
        key: String,
        value: String,
        allowed: &'static str,
    },
    #[error("cannot find the config folder (no HOME or APPDATA)")]
    NoConfigDir,
    #[error("cannot read or write settings: {0}")]
    Io(#[from] std::io::Error),
    #[error("settings file is broken: {0}")]
    Json(#[from] serde_json::Error),
}

impl Settings {
    /// Every setting with the values it accepts, for help screens.
    pub const KEYS: &[(&str, &str)] = &[
        ("theme", "default | art"),
        ("mode", "dark | light"),
        ("language", "auto | en | ru, language of the interface"),
        ("scale", "0.7 – 2, size of the interface"),
        ("gizmo", "0.4 – 3, size of the move/rotate/scale handles"),
        ("grid", "on | off, the grid on the plate"),
        ("volume", "on | off, the box of the build volume"),
        ("overhangs", "on | off, color the faces that need supports"),
        (
            "below",
            "on | off, seen from below the plate shows only the outline of the base",
        ),
        ("orbit", "0.3 – 3, how fast the view turns"),
        (
            "invert_orbit",
            "on | off, turn the view the other way round",
        ),
        ("invert_zoom", "on | off, wheel up zooms out"),
        (
            "level",
            "light | medium | heavy, support level of a new project",
        ),
        (
            "islands_check",
            "on | off, look for unsupported islands after adding supports",
        ),
        (
            "autosave",
            "0 – 120 minutes between autosaves of an unsaved project (0 = off)",
        ),
        (
            "last_folder",
            "on | off, file dialogs start in the folder used last",
        ),
        ("folder", "folder the file dialogs start in"),
        (
            "overwrite",
            "on | off, ask before an export overwrites a file",
        ),
        (
            "history",
            "0 – 100000 exports kept in the print history (0 = all)",
        ),
        (
            "threads",
            "0 – 256 threads for slicing (0 = all; applies from the next start)",
        ),
        ("console", "100 – 10000 lines kept in the console"),
        (
            "key.<action>",
            "keys for an action, e.g. key.orient=Ctrl+Shift+O; `default` resets, `none` turns off",
        ),
    ];

    fn word(v: bool) -> String {
        if v { "on".into() } else { "off".into() }
    }

    fn parse_bool(value: &str) -> Option<bool> {
        match value.trim().to_ascii_lowercase().as_str() {
            "true" | "on" | "yes" | "1" => Some(true),
            "false" | "off" | "no" | "0" => Some(false),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Result<String, SettingsError> {
        Ok(match key {
            "theme" => self.theme.to_string(),
            "mode" => self.mode.to_string(),
            "language" => self.language.to_string(),
            "scale" => format!("{}", self.ui_scale),
            "gizmo" => format!("{}", self.gizmo_size),
            "grid" => Self::word(self.show_grid),
            "volume" => Self::word(self.show_build_volume),
            "overhangs" => Self::word(self.show_overhangs),
            "below" => Self::word(self.outline_below_plate),
            "orbit" => format!("{}", self.orbit_speed),
            "invert_orbit" => Self::word(self.invert_orbit),
            "invert_zoom" => Self::word(self.invert_zoom),
            "level" => self.default_support_level.name().to_string(),
            "islands_check" => Self::word(self.check_islands_after_supports),
            "autosave" => self.autosave_minutes.to_string(),
            "last_folder" => Self::word(self.remember_last_folder),
            "folder" => self.last_folder.clone(),
            "overwrite" => Self::word(self.export_ask_overwrite),
            "history" => self.history_limit.to_string(),
            "threads" => self.slice_threads.to_string(),
            "console" => self.console_lines.to_string(),
            k if k.starts_with("key.") => self
                .keys
                .get(&k[4..])
                .cloned()
                .unwrap_or_else(|| "default".into()),
            _ => return Err(SettingsError::UnknownKey(key.to_string())),
        })
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<(), SettingsError> {
        let bad = |allowed| SettingsError::BadValue {
            key: key.to_string(),
            value: value.to_string(),
            allowed,
        };
        let flag = |v: &str| Self::parse_bool(v).ok_or_else(|| bad("on or off"));
        let number = |v: &str, lo: f32, hi: f32, what: &'static str| {
            let n: f32 = v.parse().map_err(|_| bad(what))?;
            if !n.is_finite() || n < lo || n > hi {
                return Err(bad(what));
            }
            Ok(n)
        };
        let whole = |v: &str, lo: u32, hi: u32, what: &'static str| {
            let n: u32 = v.parse().map_err(|_| bad(what))?;
            if n < lo || n > hi {
                return Err(bad(what));
            }
            Ok(n)
        };
        match key {
            "theme" => self.theme = value.parse().map_err(|_| bad("default or art"))?,
            "mode" => self.mode = value.parse().map_err(|_| bad("dark or light"))?,
            "language" => self.language = value.parse().map_err(|_| bad("auto, en or ru"))?,
            "scale" => self.ui_scale = number(value, 0.7, 2.0, "a number from 0.7 to 2")?,
            "gizmo" => {
                self.gizmo_size = number(
                    value,
                    GIZMO_SIZES.0,
                    GIZMO_SIZES.1,
                    "a number from 0.4 to 3",
                )?
            }
            "grid" => self.show_grid = flag(value)?,
            "volume" => self.show_build_volume = flag(value)?,
            "overhangs" => self.show_overhangs = flag(value)?,
            "below" => self.outline_below_plate = flag(value)?,
            "orbit" => self.orbit_speed = number(value, 0.3, 3.0, "a number from 0.3 to 3")?,
            "invert_orbit" => self.invert_orbit = flag(value)?,
            "invert_zoom" => self.invert_zoom = flag(value)?,
            "level" => {
                self.default_support_level = copal_presets::SupportLevel::parse(value)
                    .ok_or_else(|| bad("light, medium or heavy"))?
            }
            "islands_check" => self.check_islands_after_supports = flag(value)?,
            "autosave" => self.autosave_minutes = whole(value, 0, 120, "0 to 120 minutes")?,
            "last_folder" => self.remember_last_folder = flag(value)?,
            "folder" => self.last_folder = value.trim().to_string(),
            "overwrite" => self.export_ask_overwrite = flag(value)?,
            "history" => self.history_limit = whole(value, 0, 100_000, "0 to 100000")?,
            "threads" => self.slice_threads = whole(value, 0, 256, "0 to 256")?,
            "console" => self.console_lines = whole(value, 100, 10_000, "100 to 10000")?,
            k if k.len() > 4 && k.starts_with("key.") => {
                // The apps check the action name and the keys; here they are only stored.
                let action = k[4..].to_string();
                match value.trim() {
                    "default" | "reset" => {
                        self.keys.remove(&action);
                    }
                    "none" | "off" => {
                        self.keys.insert(action, String::new());
                    }
                    v => {
                        self.keys.insert(action, v.to_string());
                    }
                }
            }
            _ => return Err(SettingsError::UnknownKey(key.to_string())),
        }
        Ok(())
    }

    /// Limits that only take effect when the program starts (the thread pool).
    pub fn apply_at_startup(&self) {
        if self.slice_threads > 0 {
            // Works only before the first parallel job; a second call is ignored.
            let _ = rayon::ThreadPoolBuilder::new()
                .num_threads(self.slice_threads as usize)
                .build_global();
        }
    }

    /// The color mode in use.
    pub fn effective_mode(&self) -> ColorMode {
        self.mode
    }

    /// Where settings are stored.
    pub fn path() -> Result<PathBuf, SettingsError> {
        config_dir()
            .map(|d| d.join("settings.json"))
            .ok_or(SettingsError::NoConfigDir)
    }

    /// Loads settings. A missing file gives the defaults; a broken file is an error.
    pub fn load_from(path: &Path) -> Result<Self, SettingsError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save_to(&self, path: &Path) -> Result<(), SettingsError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)? + "\n")?;
        Ok(())
    }

    /// Loads from the standard place. Apps use this at startup: any problem means defaults.
    pub fn load_or_default() -> Self {
        Self::path()
            .and_then(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), SettingsError> {
        self.save_to(&Self::path()?)
    }
}

/// The user config folder for Copal.
pub fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("COPAL_CONFIG_DIR") {
        return Some(PathBuf::from(dir));
    }
    if cfg!(windows) {
        return std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Copal"));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("copal"))
}

/// Folder for data Copal keeps for the user, like the print history.
/// `COPAL_DATA_DIR` overrides it (tests and portable installs use that).
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("COPAL_DATA_DIR") {
        return Some(PathBuf::from(dir));
    }
    if cfg!(windows) {
        return std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Copal"));
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("copal"))
}

impl fmt::Display for ThemeStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Default => "default",
            Self::Art => "art",
        })
    }
}

impl FromStr for ThemeStyle {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s.to_ascii_lowercase().as_str() {
            "default" => Ok(Self::Default),
            "art" => Ok(Self::Art),
            _ => Err(()),
        }
    }
}

impl fmt::Display for ColorMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Dark => "dark",
            Self::Light => "light",
        })
    }
}

impl FromStr for ColorMode {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s.to_ascii_lowercase().as_str() {
            "dark" => Ok(Self::Dark),
            "light" => Ok(Self::Light),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Auto => "auto",
            Self::En => "en",
            Self::Ru => "ru",
        })
    }
}

impl FromStr for Language {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "en" | "english" => Ok(Self::En),
            "ru" | "russian" => Ok(Self::Ru),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_default_theme_and_dark() {
        let s = Settings::default();
        assert_eq!(s.theme, ThemeStyle::Default);
        assert_eq!(s.mode, ColorMode::Dark);
    }

    #[test]
    fn set_and_get() {
        let mut s = Settings::default();
        s.set("theme", "Art").unwrap();
        s.set("mode", "light").unwrap();
        s.set("language", "ru").unwrap();
        assert_eq!(s.get("theme").unwrap(), "art");
        assert_eq!(s.get("mode").unwrap(), "light");
        assert_eq!(s.get("language").unwrap(), "ru");
        assert!(s.set("language", "de").is_err());
        s.set("language", "auto").unwrap();
        assert_eq!(s.language, Language::Auto);
        assert_eq!(
            s.effective_mode(),
            ColorMode::Light,
            "art has a light version too"
        );
        s.set("gizmo", "1.5").unwrap();
        assert_eq!(s.gizmo_size, 1.5);
        assert!(s.set("gizmo", "9").is_err());
        assert!(matches!(
            s.set("theme", "neon"),
            Err(SettingsError::BadValue { .. })
        ));
        s.set("grid", "off").unwrap();
        assert!(!s.show_grid);
        assert_eq!(s.get("grid").unwrap(), "off");
        assert!(s.set("grid", "maybe").is_err());
        s.set("level", "heavy").unwrap();
        assert_eq!(s.default_support_level, copal_presets::SupportLevel::Heavy);
        assert!(s.set("level", "huge").is_err());
        s.set("autosave", "0").unwrap();
        s.set("threads", "4").unwrap();
        s.set("folder", "/tmp/models").unwrap();
        assert!(s.set("threads", "1000").is_err());
        assert_eq!(s.get("folder").unwrap(), "/tmp/models");
        s.set("key.orient", "Ctrl+Shift+O").unwrap();
        assert_eq!(s.get("key.orient").unwrap(), "Ctrl+Shift+O");
        s.set("key.orient", "default").unwrap();
        assert_eq!(s.get("key.orient").unwrap(), "default");
        assert!(matches!(
            s.set("font", "big"),
            Err(SettingsError::UnknownKey(_))
        ));
    }

    #[test]
    fn file_round_trip_and_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/settings.json");
        assert_eq!(Settings::load_from(&path).unwrap(), Settings::default());
        let s = Settings {
            theme: ThemeStyle::Art,
            mode: ColorMode::Light,
            gizmo_size: 1.25,
            panels: Panels {
                console: false,
                ..Panels::default()
            },
            keys: [("orient".to_string(), "Ctrl+Shift+O".to_string())].into(),
            ..Settings::default()
        };
        s.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path).unwrap(), s);
    }

    #[test]
    fn unknown_fields_are_ignored_and_broken_files_fail() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"theme":"art","future_option":42}"#).unwrap();
        assert_eq!(Settings::load_from(&path).unwrap().theme, ThemeStyle::Art);
        std::fs::write(&path, "{ not json").unwrap();
        assert!(matches!(
            Settings::load_from(&path),
            Err(SettingsError::Json(_))
        ));
    }
}
