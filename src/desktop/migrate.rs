//! One-shot migration from previous brands of the app.
//!
//! Tori was formerly published as **Flux** (and, before that, as the
//! **Aura** fork). The first time Tori starts it imports `~/.config/<old>`
//! and `~/.cache/<old>` and replaces the old autostart entry, so users keep
//! their library, favourites and settings after the rebrand.

use std::path::{Path, PathBuf};

/// Previous data-directory names, newest first.
const LEGACY_NAMES: [&str; 2] = ["flux", "aura"];

/// Autostart entries written by previous brands.
const LEGACY_AUTOSTART: [&str; 4] = [
    "io.github.flux.Flux.desktop",
    "io.github.antwny.aura.desktop",
    "io.github.antwny.Aura.desktop",
    "aura.desktop",
];

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}

fn config_root() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg);
        }
    }
    home().join(".config")
}

fn cache_root() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg);
        }
    }
    home().join(".cache")
}

/// Imports data from the newest legacy brand found, if Tori has none yet.
///
/// The configuration is copied (it is small and lets a user roll back);
/// the cache (thumbnails, scaled frames) is moved when possible, falling
/// back to a copy across filesystems. Never fails: migration must not block
/// startup.
pub fn migrate_legacy_data() {
    migrate_dir(&config_root(), false);
    migrate_dir(&cache_root(), true);
    migrate_autostart();
}

fn migrate_dir(root: &Path, prefer_move: bool) {
    let target = root.join("tori");
    if target.exists() {
        return;
    }
    let Some(legacy) = LEGACY_NAMES.iter().map(|n| root.join(n)).find(|p| p.is_dir()) else {
        return;
    };
    if prefer_move && std::fs::rename(&legacy, &target).is_ok() {
        return;
    }
    let _ = copy_dir(&legacy, &target);
}

/// Replaces any legacy autostart entry with Tori's own.
fn migrate_autostart() {
    let mut had_autostart = false;
    for dir in [crate::engine::mpvpaper::WallpaperEngine::autostart_dir(), config_root().join("autostart")] {
        for name in LEGACY_AUTOSTART {
            let legacy = dir.join(name);
            if legacy.exists() {
                had_autostart = true;
                let _ = std::fs::remove_file(&legacy);
            }
        }
    }
    if had_autostart && !crate::engine::mpvpaper::WallpaperEngine::is_autostart_enabled() {
        let _ = crate::engine::mpvpaper::WallpaperEngine::write_autostart();
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    for entry in walkdir::WalkDir::new(from).into_iter().filter_map(|e| e.ok()) {
        let src = entry.path();
        let relative = src.strip_prefix(from).unwrap_or(src);
        let dst = to.join(relative);

        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dst)?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Errors on individual files (permissions, sockets…) are ignored:
            // migration must never block startup.
            let _ = std::fs::copy(src, &dst);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_roots_are_absolute() {
        assert!(config_root().is_absolute());
        assert!(cache_root().is_absolute());
    }

    #[test]
    fn test_copy_dir_roundtrip() {
        let base = std::env::temp_dir().join(format!("tori_migrate_{}", std::process::id()));
        let src = base.join("aura");
        let dst = base.join("tori");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("config.json"), "{}").unwrap();
        std::fs::write(src.join("sub/data.txt"), "hello").unwrap();

        copy_dir(&src, &dst).unwrap();
        assert_eq!(std::fs::read_to_string(dst.join("config.json")).unwrap(), "{}");
        assert_eq!(std::fs::read_to_string(dst.join("sub/data.txt")).unwrap(), "hello");

        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn test_migrate_dir_prefers_newest_legacy_name() {
        let base = std::env::temp_dir().join(format!("tori_migrate_dir_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("flux")).unwrap();
        std::fs::create_dir_all(base.join("aura")).unwrap();
        std::fs::write(base.join("flux/config.json"), "flux").unwrap();
        std::fs::write(base.join("aura/config.json"), "aura").unwrap();

        migrate_dir(&base, true);
        assert_eq!(std::fs::read_to_string(base.join("tori/config.json")).unwrap(), "flux");
        assert!(!base.join("flux").exists(), "cache should be moved, not copied");

        // A second run must never overwrite existing Tori data.
        std::fs::create_dir_all(base.join("flux")).unwrap();
        std::fs::write(base.join("flux/config.json"), "newer").unwrap();
        migrate_dir(&base, false);
        assert_eq!(std::fs::read_to_string(base.join("tori/config.json")).unwrap(), "flux");

        let _ = std::fs::remove_dir_all(base);
    }
}
