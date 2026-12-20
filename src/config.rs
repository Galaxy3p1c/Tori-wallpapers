use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Auto,
    Dark,
    Light,
    Manual,
}

/// Light/dark look of Tori's own window (not the desktop's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiTheme {
    #[default]
    System,
    Light,
    Dark,
}

/// Accent colour of Tori's own controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiAccent {
    #[default]
    Mint,
    Violet,
    Rose,
    Sand,
    Blue,
}

impl UiAccent {
    pub const ALL: [UiAccent; 5] = [UiAccent::Mint, UiAccent::Violet, UiAccent::Rose, UiAccent::Sand, UiAccent::Blue];

    /// sRGB components in 0..=1.
    pub fn rgb(self) -> (f32, f32, f32) {
        match self {
            UiAccent::Mint => (0.584, 0.902, 0.690),   // #95E6B0
            UiAccent::Violet => (0.545, 0.361, 0.965), // #8B5CF6, the logo's purple
            UiAccent::Rose => (0.851, 0.612, 0.773),   // #D99CC5
            UiAccent::Sand => (0.788, 0.761, 0.580),   // #C9C294
            UiAccent::Blue => (0.494, 0.651, 0.851),   // #7EA6D9
        }
    }
}

/// Thumbnail size in the gallery carousel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    Compact,
    #[default]
    Wide,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Auto
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitcherStyle {
    Classic,
    Cinematic,
    Honeycomb,
}

impl Default for SwitcherStyle {
    fn default() -> Self {
        SwitcherStyle::Honeycomb
    }
}

fn default_auto_dark() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub version: Option<String>,
    pub current: Option<String>,
    pub wallpapers: HashMap<String, String>,
    pub dirs: Vec<String>,
    pub custom_videos: Vec<String>,
    pub output: String,
    pub scaling: HashMap<String, String>,
    pub auto_theme: bool,
    #[serde(default = "default_auto_dark")]
    pub auto_dark: bool,
    #[serde(default)]
    pub theme_mode: ThemeMode,
    pub rotation: bool,
    pub interval: u64, // In minutes
    pub order: String,  // "random" | "sequential"
    pub seq_index: usize,
    pub mute: bool,
    #[serde(default = "default_volume")]
    pub volume: u8,
    pub hwdec: String, // "auto-safe" | "vaapi" | "nvdec" | "no"
    #[serde(default = "default_gpu_preference")]
    pub gpu_preference: String, // "auto" | "discrete" | "integrated" | render node
    pub smart_pause: bool,
    #[serde(default = "default_auto_pause")]
    pub auto_pause: bool,
    #[serde(default)]
    pub pause_on_battery: bool,
    pub keep_running_on_close: bool,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default = "default_library_sort")]
    pub library_sort: String,
    #[serde(default)]
    pub rotation_only_favorites: bool,
    #[serde(default = "default_tray_click_action")]
    pub tray_click_action: String,
    #[serde(default)]
    pub switcher_only_favorites: bool,
    #[serde(default = "default_switcher_position")]
    pub switcher_position: String,
    #[serde(default)]
    pub switcher_style: SwitcherStyle,
    #[serde(default)]
    pub ui_theme: UiTheme,
    #[serde(default)]
    pub ui_accent: UiAccent,
    #[serde(default)]
    pub ui_density: UiDensity,
    #[serde(default)]
    pub reduce_motion: bool,
}

fn default_switcher_position() -> String {
    "top".to_string()
}

fn default_tray_click_action() -> String {
    "switcher".to_string()
}

fn default_library_sort() -> String {
    "newest".to_string()
}

fn default_auto_pause() -> bool {
    true
}

fn default_volume() -> u8 {
    100
}

fn default_gpu_preference() -> String {
    "auto".to_string()
}

fn default_language() -> String {
    crate::i18n::detect_system_language().code().to_string()
}

fn resolve_xdg_user_dir(name: &str) -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME") {
        let user_dirs_file = PathBuf::from(&home).join(".config/user-dirs.dirs");
        if let Ok(content) = std::fs::read_to_string(user_dirs_file) {
            let key = format!("XDG_{}_DIR=", name.to_uppercase());
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with(&key) {
                    let val = trimmed.trim_start_matches(&key).trim_matches('"');
                    let expanded = val.replace("$HOME", &home);
                    let p = PathBuf::from(expanded);
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
        }
    }

    if let Ok(output) = std::process::Command::new("xdg-user-dir").arg(name).output() {
        if output.status.success() {
            let path_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path_str.is_empty() {
                let p = PathBuf::from(path_str);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub fn default_library_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());

    // 1. Local wallpapers dir (always first)
    dirs.push(Config::config_dir().join("wallpapers").to_string_lossy().to_string());

    // 2. Specific wallpaper subdirectories only (never general Downloads or root Videos/Pictures)
    if let Some(p) = resolve_xdg_user_dir("PICTURES") {
        for sub in &["Wallpapers", "Wallpaper", "Fondos"] {
            let wall_sub = p.join(sub);
            if wall_sub.exists() {
                let s = wall_sub.to_string_lossy().to_string();
                if !dirs.contains(&s) { dirs.push(s); }
            }
        }
    }
    if let Some(v) = resolve_xdg_user_dir("VIDEOS") {
        for sub in &["Wallpapers", "Wallpaper", "Fondos"] {
            let wall_sub = v.join(sub);
            if wall_sub.exists() {
                let s = wall_sub.to_string_lossy().to_string();
                if !dirs.contains(&s) { dirs.push(s); }
            }
        }
    }

    // 3. Fallback dedicated wallpaper candidates (multilingual & common paths)
    let candidates = [
        format!("{}/Pictures/Wallpapers", home),
        format!("{}/Pictures/Wallpaper", home),
        format!("{}/Imágenes/Wallpapers", home),
        format!("{}/Videos/Wallpapers", home),
        format!("{}/Videos/Wallpaper", home),
        format!("{}/Vídeos/Wallpapers", home),
        format!("{}/Wallpapers", home),
        format!("{}/Fondos", home),
    ];

    for c in candidates {
        if std::path::Path::new(&c).exists() && !dirs.contains(&c) {
            dirs.push(c);
        }
    }

    // If only the local wallpapers dir was added, also provide the standard Pictures/Wallpapers path
    if dirs.len() <= 1 {
        dirs.push(format!("{}/Pictures/Wallpapers", home));
    }

    dirs
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: Some(env!("CARGO_PKG_VERSION").into()),
            current: None,
            wallpapers: HashMap::new(),
            dirs: default_library_dirs(),
            custom_videos: Vec::new(),
            output: "*".into(),
            scaling: HashMap::new(),
            auto_theme: true,
            auto_dark: true,
            theme_mode: ThemeMode::Auto,
            rotation: false,
            interval: 30,
            order: "random".into(),
            seq_index: 0,
            mute: true,
            volume: 100,
            hwdec: "auto-safe".into(),
            gpu_preference: default_gpu_preference(),
            smart_pause: true,
            auto_pause: true,
            pause_on_battery: false,
            keep_running_on_close: true,
            autostart: false,
            language: default_language(),
            favorites: Vec::new(),
            library_sort: default_library_sort(),
            rotation_only_favorites: false,
            tray_click_action: default_tray_click_action(),
            switcher_only_favorites: false,
            switcher_position: default_switcher_position(),
            switcher_style: SwitcherStyle::Honeycomb,
            ui_theme: UiTheme::System,
            ui_accent: UiAccent::Mint,
            ui_density: UiDensity::Wide,
            reduce_motion: false,
        }
    }
}

/// Applies schema migrations to a loaded configuration.
///
/// Returns `true` when the configuration should be written back to disk.
/// The app version is stored in `version`; HUD style migration only happens
/// for configurations predating 1.6.0, so user choices are never reset.
fn apply_version_migrations(cfg: &mut Config, old_ver: Option<&str>) -> bool {
    let current_ver = env!("CARGO_PKG_VERSION");
    let needs_hud_migration = old_ver
        .map(|v| {
            let clean = v.trim_start_matches('v');
            let mut parts = clean.split('.');
            let maj = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
            let min = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
            (maj, min) < (1, 6)
        })
        .unwrap_or(true);

    let mut changed = false;
    if needs_hud_migration && cfg.switcher_style != SwitcherStyle::Honeycomb {
        cfg.switcher_style = SwitcherStyle::Honeycomb;
        changed = true;
    }
    if old_ver != Some(current_ver) {
        cfg.version = Some(current_ver.into());
        changed = true;
    }
    changed
}

impl Config {
    pub fn config_dir() -> PathBuf {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("tori");
            }
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".config").join("tori")
    }

    pub fn config_file() -> PathBuf {
        Self::config_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_file();
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(mut cfg) = serde_json::from_str::<Config>(&content) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                        if val.get("theme_mode").is_none() {
                            if let Some(false) = val.get("auto_dark").and_then(|v| v.as_bool()) {
                                cfg.theme_mode = ThemeMode::Manual;
                            }
                        }
                        // HUD style migration: configurations older than 1.6.0
                        // get the Honeycomb HUD once, without ever resetting a
                        // user's choice on later upgrades.
                        let old_ver = val.get("version").and_then(|v| v.as_str());
                        if apply_version_migrations(&mut cfg, old_ver) {
                            let _ = cfg.save();
                        }
                    }
                    // Sanitize dirs: remove default Downloads / Descargas if present from previous versions
                    cfg.dirs.retain(|d| {
                        let p = std::path::Path::new(d);
                        let is_downloads = p.file_name()
                            .and_then(|n| n.to_str())
                            .map(|name| name.eq_ignore_ascii_case("downloads") || name.eq_ignore_ascii_case("descargas"))
                            .unwrap_or(false);
                        !is_downloads
                    });

                    // If all dirs in config no longer exist, refresh with default library dirs
                    let has_valid_dir = cfg.dirs.iter().any(|d| std::path::Path::new(d).exists());
                    if !has_valid_dir {
                        for d in default_library_dirs() {
                            if !cfg.dirs.contains(&d) {
                                cfg.dirs.push(d);
                            }
                        }
                    }
                    // Sanitize interval to reasonable range [1, 1440] (default to 30 if zero)
                    if cfg.interval == 0 {
                        cfg.interval = 30;
                    } else {
                        cfg.interval = cfg.interval.clamp(1, 1440);
                    }

                    return cfg;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;
        let content = serde_json::to_string_pretty(self)?;
        let target = Self::config_file();
        let pid = std::process::id();
        let tmp = dir.join(format!("config.json.tmp.{}", pid));
        std::fs::write(&tmp, content)?;
        std::fs::rename(&tmp, &target)?;
        Ok(())
    }

    pub fn is_favorite(&self, path: &str) -> bool {
        self.favorites.iter().any(|f| f == path)
    }

    pub fn toggle_favorite(&mut self, path: &str) -> bool {
        if let Some(pos) = self.favorites.iter().position(|f| f == path) {
            self.favorites.remove(pos);
            false
        } else {
            self.favorites.push(path.to_string());
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = Config::default();
        assert_eq!(cfg.order, "random");
        assert_eq!(cfg.interval, 30);
        assert!(cfg.auto_theme);
        assert!(cfg.auto_dark);
        assert_eq!(cfg.theme_mode, ThemeMode::Auto);
        assert!(cfg.mute);
        assert!(cfg.smart_pause);
        assert!(cfg.keep_running_on_close);
        assert_eq!(cfg.volume, 100);
        assert!(!cfg.pause_on_battery);
        assert_eq!(cfg.hwdec, "auto-safe");
        assert_eq!(cfg.gpu_preference, "auto");
        assert_eq!(cfg.output, "*");
        assert!(!cfg.dirs.is_empty());
        assert!(!cfg.dirs.iter().any(|d| d.to_lowercase().ends_with("downloads") || d.to_lowercase().ends_with("descargas")));
        assert!(!cfg.autostart);
        assert!(!cfg.rotation_only_favorites);
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let mut cfg = Config::default();
        cfg.wallpapers.insert("DP-1".into(), "/path/to/vid.mp4".into());
        cfg.scaling.insert("DP-1".into(), "fill".into());
        cfg.current = Some("/path/to/vid.mp4".into());
        cfg.language = "en".into();
        cfg.rotation_only_favorites = true;

        let json = serde_json::to_string_pretty(&cfg).expect("serialize config");
        let deserialized: Config = serde_json::from_str(&json).expect("deserialize config");

        assert_eq!(deserialized.current, Some("/path/to/vid.mp4".into()));
        assert_eq!(deserialized.wallpapers.get("DP-1").unwrap(), "/path/to/vid.mp4");
        assert_eq!(deserialized.scaling.get("DP-1").unwrap(), "fill");
        assert_eq!(deserialized.language, "en");
        assert!(deserialized.rotation_only_favorites);
    }

    #[test]
    fn test_config_backward_compatibility_missing_language() {
        // Old configs without the "language" key should deserialize properly
        let old_json = r#"{
            "current": null,
            "wallpapers": {},
            "dirs": ["/home/test/Videos"],
            "custom_videos": [],
            "output": "*",
            "scaling": {},
            "auto_theme": true,
            "auto_dark": true,
            "rotation": false,
            "interval": 30,
            "order": "random",
            "seq_index": 0,
            "mute": true,
            "hwdec": "auto-safe",
            "smart_pause": true,
            "keep_running_on_close": true
        }"#;

        let cfg: Result<Config, _> = serde_json::from_str(old_json);
        assert!(cfg.is_ok());
        let cfg = cfg.unwrap();
        assert!(!cfg.language.is_empty());
        assert!(cfg.auto_pause);
        assert_eq!(cfg.theme_mode, ThemeMode::Auto);
        assert_eq!(cfg.gpu_preference, "auto");
        // Appearance preferences added in the gallery redesign default safely.
        assert_eq!(cfg.ui_theme, UiTheme::System);
        assert_eq!(cfg.ui_accent, UiAccent::Mint);
        assert_eq!(cfg.ui_density, UiDensity::Wide);
        assert!(!cfg.reduce_motion);
    }

    #[test]
    fn test_appearance_preferences_roundtrip() {
        let mut cfg = Config::default();
        cfg.ui_theme = UiTheme::Light;
        cfg.ui_accent = UiAccent::Rose;
        cfg.ui_density = UiDensity::Compact;
        cfg.reduce_motion = true;
        let json = serde_json::to_string(&cfg).expect("serialize config");
        assert!(json.contains("\"ui_theme\":\"light\""));
        let back: Config = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(back.ui_theme, UiTheme::Light);
        assert_eq!(back.ui_accent, UiAccent::Rose);
        assert_eq!(back.ui_density, UiDensity::Compact);
        assert!(back.reduce_motion);
    }

    #[test]
    fn test_theme_mode_serialization() {
        for mode in [ThemeMode::Auto, ThemeMode::Dark, ThemeMode::Light, ThemeMode::Manual] {
            let mut cfg = Config::default();
            cfg.theme_mode = mode;
            let json = serde_json::to_string(&cfg).expect("serialize");
            let deserialized: Config = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(deserialized.theme_mode, mode);
        }
    }

    #[test]
    fn test_config_paths() {
        let dir = Config::config_dir();
        let file = Config::config_file();
        assert!(dir.ends_with(".config/tori"));
        assert!(file.ends_with(".config/tori/config.json"));
    }

    #[test]
    fn test_favorites_and_sort() {
        let mut cfg = Config::default();
        assert_eq!(cfg.library_sort, "newest");
        assert!(!cfg.is_favorite("/path/to/test.mp4"));

        assert!(cfg.toggle_favorite("/path/to/test.mp4"));
        assert!(cfg.is_favorite("/path/to/test.mp4"));

        assert!(!cfg.toggle_favorite("/path/to/test.mp4"));
        assert!(!cfg.is_favorite("/path/to/test.mp4"));

        assert!(!cfg.rotation_only_favorites);
        cfg.rotation_only_favorites = true;
        assert!(cfg.rotation_only_favorites);
    }

    #[test]
    fn test_rotation_only_favorites_pool() {
        let mut cfg = Config::default();
        let paths = vec![
            "/wallpapers/1.mp4".to_string(),
            "/wallpapers/2.mp4".to_string(),
            "/wallpapers/3.mp4".to_string(),
        ];

        // 1. When rotation_only_favorites is false: pool includes all
        let pool: Vec<&String> = if cfg.rotation_only_favorites {
            let favs: Vec<&String> = paths.iter().filter(|p| cfg.is_favorite(p)).collect();
            if favs.is_empty() { paths.iter().collect() } else { favs }
        } else {
            paths.iter().collect()
        };
        assert_eq!(pool.len(), 3);

        // 2. When rotation_only_favorites is true, but no favorites: falls back to all
        cfg.rotation_only_favorites = true;
        let pool: Vec<&String> = if cfg.rotation_only_favorites {
            let favs: Vec<&String> = paths.iter().filter(|p| cfg.is_favorite(p)).collect();
            if favs.is_empty() { paths.iter().collect() } else { favs }
        } else {
            paths.iter().collect()
        };
        assert_eq!(pool.len(), 3);

        // 3. When favorites are added: filters strictly to favorites
        cfg.toggle_favorite("/wallpapers/2.mp4");
        assert!(cfg.is_favorite("/wallpapers/2.mp4"));
        let pool: Vec<&String> = if cfg.rotation_only_favorites {
            let favs: Vec<&String> = paths.iter().filter(|p| cfg.is_favorite(p)).collect();
            if favs.is_empty() { paths.iter().collect() } else { favs }
        } else {
            paths.iter().collect()
        };
        assert_eq!(pool.len(), 1);
        assert_eq!(pool[0], "/wallpapers/2.mp4");
    }

    #[test]
    fn test_switcher_config() {
        let mut cfg = Config::default();
        assert_eq!(cfg.tray_click_action, "switcher");
        assert!(!cfg.switcher_only_favorites);
        assert_eq!(cfg.switcher_position, "top");
        assert_eq!(cfg.switcher_style, SwitcherStyle::Honeycomb);

        cfg.tray_click_action = "main_window".to_string();
        cfg.switcher_only_favorites = true;
        cfg.switcher_position = "left".to_string();
        cfg.switcher_style = SwitcherStyle::Classic;
        assert_eq!(cfg.tray_click_action, "main_window");
        assert!(cfg.switcher_only_favorites);
        assert_eq!(cfg.switcher_position, "left");
        assert_eq!(cfg.switcher_style, SwitcherStyle::Classic);

        let json = serde_json::to_string(&cfg).expect("serialize");
        let deserialized: Config = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(deserialized.switcher_style, SwitcherStyle::Classic);

        cfg.switcher_style = SwitcherStyle::Honeycomb;
        let json_honeycomb = serde_json::to_string(&cfg).expect("serialize honeycomb");
        assert!(json_honeycomb.contains("\"switcher_style\":\"honeycomb\""));
        let deserialized_honeycomb: Config = serde_json::from_str(&json_honeycomb).expect("deserialize honeycomb");
        assert_eq!(deserialized_honeycomb.switcher_style, SwitcherStyle::Honeycomb);
    }

    #[test]
    fn test_custom_interval_serialization_and_clamping() {
        let mut cfg = Config::default();
        cfg.interval = 45;
        let json = serde_json::to_string_pretty(&cfg).expect("serialize config");
        let mut deserialized: Config = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(deserialized.interval, 45);

        // Test clamping on corrupted zero or excessive values
        deserialized.interval = 0;
        if deserialized.interval == 0 {
            deserialized.interval = 30;
        } else {
            deserialized.interval = deserialized.interval.clamp(1, 1440);
        }
        assert_eq!(deserialized.interval, 30);

        deserialized.interval = 5000;
        deserialized.interval = deserialized.interval.clamp(1, 1440);
        assert_eq!(deserialized.interval, 1440);

        deserialized.interval = 7;
        deserialized.interval = deserialized.interval.clamp(1, 1440);
        assert_eq!(deserialized.interval, 7);
    }

    #[test]
    fn test_v16_config_upgrade_migration() {
        // Simulate a legacy v1.5.0 config without "version" field and with "switcher_style": "cinematic"
        let legacy_json = r#"{
            "current": "/wallpapers/live.mp4",
            "wallpapers": { "eDP-1": "/wallpapers/live.mp4" },
            "dirs": ["/home/user/Wallpapers"],
            "custom_videos": [],
            "output": "eDP-1",
            "scaling": {},
            "auto_theme": true,
            "auto_dark": true,
            "theme_mode": "dark",
            "rotation": true,
            "interval": 15,
            "order": "random",
            "seq_index": 0,
            "mute": false,
            "volume": 80,
            "hwdec": "auto-safe",
            "gpu_preference": "auto",
            "smart_pause": true,
            "auto_pause": true,
            "pause_on_battery": true,
            "keep_running_on_close": true,
            "autostart": false,
            "language": "es",
            "favorites": ["/wallpapers/live.mp4"],
            "library_sort": "newest",
            "rotation_only_favorites": true,
            "tray_click_action": "switcher",
            "switcher_only_favorites": false,
            "switcher_position": "top",
            "switcher_style": "cinematic"
        }"#;

        let mut cfg: Config = serde_json::from_str(legacy_json).expect("deserialize legacy json");
        assert_eq!(cfg.version, None);
        assert_eq!(cfg.switcher_style, SwitcherStyle::Cinematic);
        assert_eq!(cfg.interval, 15);
        assert_eq!(cfg.volume, 80);
        assert_eq!(cfg.theme_mode, ThemeMode::Dark);
        assert!(cfg.rotation_only_favorites);

        // Apply migration logic
        let val: serde_json::Value = serde_json::from_str(legacy_json).expect("parse value");
        let old_ver = val.get("version").and_then(|v| v.as_str());
        assert!(apply_version_migrations(&mut cfg, old_ver));

        // All user custom configurations are strictly preserved:
        assert_eq!(cfg.interval, 15);
        assert_eq!(cfg.volume, 80);
        assert_eq!(cfg.theme_mode, ThemeMode::Dark);
        assert!(cfg.rotation_only_favorites);
        assert_eq!(cfg.favorites.len(), 1);
        assert_eq!(cfg.output, "eDP-1");

        // But switcher_style upgraded to Honeycomb by default:
        assert_eq!(cfg.switcher_style, SwitcherStyle::Honeycomb);
        assert_eq!(cfg.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));

        // If user now explicitly changes to Classic or Cinematic, it persists:
        cfg.switcher_style = SwitcherStyle::Classic;
        let v16_json = serde_json::to_string(&cfg).expect("serialize v16");
        let val16: serde_json::Value = serde_json::from_str(&v16_json).expect("parse v16 value");
        let mut cfg16: Config = serde_json::from_str(&v16_json).expect("deserialize v16");
        let ver16 = val16.get("version").and_then(|v| v.as_str());
        assert!(!apply_version_migrations(&mut cfg16, ver16));
        assert_eq!(cfg16.switcher_style, SwitcherStyle::Classic, "User choice must be preserved once on 1.6.0+");
    }

    #[test]
    fn test_v161_to_v2_preserves_switcher_style() {
        let mut cfg = Config::default();
        cfg.switcher_style = SwitcherStyle::Cinematic;
        assert!(apply_version_migrations(&mut cfg, Some("1.6.1")));
        assert_eq!(cfg.switcher_style, SwitcherStyle::Cinematic);
        assert_eq!(cfg.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
    }
}
