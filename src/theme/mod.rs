pub mod colors;
pub mod palette;

pub use palette::{apply_cosmic_mode, apply_cosmic_theme, extract_palette};

use crate::config::ThemeMode;
use crate::desktop::{theme as desktop_theme, DesktopEnv, DesktopFamily};
use std::path::Path;

/// Applies wallpaper-derived theming on the current desktop.
///
/// COSMIC keeps using its native config files; KDE Plasma, GNOME and other
/// GTK desktops go through their own command-line interfaces.
pub fn apply_system_theme(thumb_path: &Path, auto_theme: bool, theme_mode: ThemeMode) -> bool {
    let env = DesktopEnv::get();
    if env.family == DesktopFamily::Cosmic {
        return apply_cosmic_theme(thumb_path, auto_theme, theme_mode);
    }

    let palette = extract_palette(thumb_path);
    let mut applied = false;

    match theme_mode {
        ThemeMode::Dark => applied |= desktop_theme::apply_mode(env.family, true),
        ThemeMode::Light => applied |= desktop_theme::apply_mode(env.family, false),
        ThemeMode::Auto => {
            if let Some(ref pal) = palette {
                applied |= desktop_theme::apply_mode(env.family, pal.is_dark);
            }
        }
        ThemeMode::Manual => {}
    }

    if auto_theme {
        if let Some(pal) = palette {
            let color = pal.dominant_color;
            let accent = desktop_theme::Accent {
                r: (color.r * 255.0).round().clamp(0.0, 255.0) as u8,
                g: (color.g * 255.0).round().clamp(0.0, 255.0) as u8,
                b: (color.b * 255.0).round().clamp(0.0, 255.0) as u8,
            };
            applied |= desktop_theme::apply_accent(env.family, accent, pal.is_dark);
        }
    }

    applied
}

/// Switches the desktop between dark and light appearance.
pub fn apply_system_mode(is_dark: bool) {
    let env = DesktopEnv::get();
    if env.family == DesktopFamily::Cosmic {
        apply_cosmic_mode(is_dark);
    } else {
        desktop_theme::apply_mode(env.family, is_dark);
    }
}
