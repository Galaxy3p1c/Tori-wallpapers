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

/// Tori's own look: black `#0B0A0F` base with purple `#8B5CF6` accent.
///
/// Used everywhere except COSMIC, where the app follows the system theme so
/// wallpaper-driven auto-theming stays visible in Tori itself.
pub fn brand_theme() -> cosmic::Theme {
    use cosmic::cosmic_theme::palette::{Srgb, Srgba};
    use cosmic::cosmic_theme::ThemeBuilder;

    let c = |k: cosmic::iced::Color| Srgba::new(k.r, k.g, k.b, k.a);
    let accent = colors::TORI_PRIMARY;
    let theme = ThemeBuilder::dark()
        .accent(Srgb::new(accent.r, accent.g, accent.b))
        .bg_color(c(colors::TORI_BACKGROUND))
        .primary_container_bg(c(colors::TORI_SURFACE))
        .neutral_tint(Srgb::new(accent.r, accent.g, accent.b))
        .build();
    cosmic::Theme::custom(std::sync::Arc::new(theme))
}

/// Icon theme of the running desktop, for desktops other than COSMIC.
///
/// libcosmic looks icons up in the COSMIC icon theme by default; elsewhere
/// that theme is usually missing and every symbolic icon renders blank. This
/// returns the theme the user has chosen on their desktop instead.
pub fn system_icon_theme(family: DesktopFamily) -> String {
    if family == DesktopFamily::Kde {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")));
        if let Some(theme) = config
            .and_then(|dir| std::fs::read_to_string(dir.join("kdeglobals")).ok())
            .and_then(|text| kde_icon_theme(&text))
        {
            return theme;
        }
        return "breeze".into();
    }

    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "icon-theme"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Adwaita".into())
}

/// Reads `Theme=` from the `[Icons]` group of a `kdeglobals` file.
fn kde_icon_theme(kdeglobals: &str) -> Option<String> {
    let mut in_icons = false;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_icons = line == "[Icons]";
        } else if in_icons {
            if let Some(value) = line.strip_prefix("Theme=") {
                let value = value.trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kde_icon_theme_reads_icons_group_only() {
        let cfg = "[General]\nTheme=wrong\n\n[Icons]\nTheme=Papirus-Dark\n";
        assert_eq!(kde_icon_theme(cfg).as_deref(), Some("Papirus-Dark"));
        assert_eq!(kde_icon_theme("[General]\nTheme=x\n"), None);
    }
}
