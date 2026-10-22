//! Accent color and dark/light mode integration for the major desktops.
//!
//! COSMIC keeps its own writer in `theme::palette`; this module covers KDE
//! Plasma, GNOME and GTK-based desktops so auto-theming works everywhere.

use std::process::{Command, Stdio};

use super::env::{command_exists, DesktopFamily};

#[derive(Debug, Clone, Copy)]
pub struct Accent {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Accent {
    pub fn hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn comma(&self) -> String {
        format!("{},{},{}", self.r, self.g, self.b)
    }

    pub fn hue(&self) -> f32 {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        if delta <= f32::EPSILON {
            return 0.0;
        }
        let hue = if (max - r).abs() < f32::EPSILON {
            60.0 * (((g - b) / delta) % 6.0)
        } else if (max - g).abs() < f32::EPSILON {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };
        if hue < 0.0 {
            hue + 360.0
        } else {
            hue
        }
    }

    pub fn gnome_accent_name(&self) -> &'static str {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        // Low saturation colours map to GNOME's neutral slate accent.
        if max == 0 || (max - min) as f32 / (max as f32) < 0.18 {
            return "slate";
        }
        match self.hue() {
            h if h < 12.0 || h >= 340.0 => "red",
            h if h < 42.0 => "orange",
            h if h < 70.0 => "yellow",
            h if h < 165.0 => "green",
            h if h < 200.0 => "teal",
            h if h < 250.0 => "blue",
            h if h < 285.0 => "purple",
            _ => "pink",
        }
    }
}

pub fn apply_mode(family: DesktopFamily, is_dark: bool) -> bool {
    match family {
        DesktopFamily::Kde => apply_kde_mode(is_dark),
        DesktopFamily::Gnome | DesktopFamily::Budgie => {
            apply_gsettings("org.gnome.desktop.interface", "color-scheme", if is_dark { "prefer-dark" } else { "prefer-light" })
        }
        DesktopFamily::Cinnamon => apply_gsettings(
            "org.cinnamon.desktop.interface",
            "gtk-theme",
            if is_dark { "Mint-Y-Dark" } else { "Mint-Y" },
        ),
        // COSMIC is handled by the palette module; other desktops do not expose
        // a reliable dark/light toggle from the command line.
        _ => false,
    }
}

pub fn apply_accent(family: DesktopFamily, accent: Accent, is_dark: bool) -> bool {
    match family {
        DesktopFamily::Kde => apply_kde_accent(accent, is_dark),
        DesktopFamily::Gnome | DesktopFamily::Budgie => {
            apply_gsettings("org.gnome.desktop.interface", "accent-color", accent.gnome_accent_name())
        }
        // Cinnamon/MATE/XFCE do not have a system accent API. GTK applications
        // on KDE follow kdeglobals, so the KDE path covers the common case.
        _ => false,
    }
}

fn apply_kde_accent(accent: Accent, is_dark: bool) -> bool {
    let scheme = current_kde_scheme()
        .unwrap_or_else(|| if is_dark { "BreezeDark".into() } else { "BreezeLight".into() });

    if command_exists("plasma-apply-colorscheme") {
        return run(
            "plasma-apply-colorscheme",
            &["-a", &accent.hex(), &scheme],
        );
    }

    // Fallback: write the accent straight into kdeglobals.
    if command_exists("kwriteconfig6") {
        return run(
            "kwriteconfig6",
            &["--file", "kdeglobals", "--group", "General", "--key", "AccentColor", &accent.comma()],
        );
    }

    false
}

fn apply_kde_mode(is_dark: bool) -> bool {
    if !command_exists("plasma-apply-colorscheme") {
        return false;
    }

    let current = current_kde_scheme().unwrap_or_default();
    if !current.is_empty() && !current.to_lowercase().contains("breeze") {
        // Respect custom colour schemes (WhiteSur, Nordic, Catppuccin…).
        return false;
    }

    let target = if is_dark { "BreezeDark" } else { "BreezeLight" };
    run("plasma-apply-colorscheme", &[target])
}

fn current_kde_scheme() -> Option<String> {
    if command_exists("kreadconfig6") {
        let output = Command::new("kreadconfig6")
            .args(["--file", "kdeglobals", "--group", "General", "--key", "ColorScheme"])
            .output()
            .ok()?;
        if output.status.success() {
            let scheme = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !scheme.is_empty() {
                return Some(scheme);
            }
        }
    }
    None
}

fn apply_gsettings(schema: &str, key: &str, value: &str) -> bool {
    if !command_exists("gsettings") {
        return false;
    }
    Command::new("gsettings")
        .args(["set", schema, key, value])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn run(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accent_formats() {
        let accent = Accent { r: 255, g: 128, b: 0 };
        assert_eq!(accent.hex(), "#FF8000");
        assert_eq!(accent.comma(), "255,128,0");
    }

    #[test]
    fn test_hue_mapping() {
        assert_eq!(Accent { r: 255, g: 0, b: 0 }.gnome_accent_name(), "red");
        assert_eq!(Accent { r: 0, g: 255, b: 0 }.gnome_accent_name(), "green");
        assert_eq!(Accent { r: 0, g: 0, b: 255 }.gnome_accent_name(), "blue");
        assert_eq!(Accent { r: 128, g: 128, b: 128 }.gnome_accent_name(), "slate");
    }
}
