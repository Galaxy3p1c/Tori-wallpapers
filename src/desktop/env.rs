//! Runtime detection of the Linux session, desktop environment and the
//! capabilities each one exposes.
//!
//! Flux supports three wallpaper backends:
//!
//! * `mpvpaper` on Wayland compositors that implement `zwlr_layer_shell_v1`
//!   (COSMIC, KDE Plasma 6, Hyprland, Sway, River, Wayfire, Labwc, Niri…).
//! * `xwinwrap + mpv` on X11 sessions (when `xwinwrap` is installed).
//! * Native static wallpaper setters (KDE, GNOME, XFCE, Cinnamon, MATE,
//!   LXQt, swaybg, xwallpaper/feh) for images and as a fallback when live
//!   playback is not possible.

use std::process::Command;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    Wayland,
    X11,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopFamily {
    Cosmic,
    Kde,
    Gnome,
    Hyprland,
    Sway,
    River,
    Wayfire,
    Labwc,
    Niri,
    Xfce,
    Cinnamon,
    Mate,
    Lxqt,
    Budgie,
    /// Unknown Wayland compositor: capabilities are probed at runtime.
    Wlroots,
    /// Plain X11 window manager.
    X11,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveBackend {
    /// mpvpaper on a Wayland layer-shell compositor.
    Mpvpaper,
    /// xwinwrap + mpv on X11.
    X11Xwinwrap,
    /// No live wallpaper support: static images only.
    Static,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticSetter {
    Kde,
    Gnome,
    Xfce,
    Cinnamon,
    Mate,
    Lxqt,
    Cosmic,
    /// swaybg on wlroots compositors.
    Swaybg,
    /// xwallpaper / feh / hsetroot on X11.
    X11,
    None,
}

#[derive(Debug, Clone)]
pub struct DesktopEnv {
    pub session: SessionType,
    pub family: DesktopFamily,
    /// Raw `XDG_CURRENT_DESKTOP` / `DESKTOP_SESSION` value, useful for logs.
    pub current_desktop: String,
    /// Whether the running Wayland compositor advertises `zwlr_layer_shell_v1`.
    pub layer_shell: bool,
}

impl DesktopEnv {
    pub fn get() -> &'static Self {
        static ENV: OnceLock<DesktopEnv> = OnceLock::new();
        ENV.get_or_init(Self::detect)
    }

    pub fn detect() -> Self {
        let current_desktop = std::env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("DESKTOP_SESSION"))
            .unwrap_or_default();
        let normalized = current_desktop.to_lowercase();

        let session = detect_session();
        let family = detect_family(&normalized, session);

        // Never trust the compositor name alone: probe the protocol list when
        // we are actually inside a Wayland session.
        let layer_shell = if session == SessionType::Wayland {
            probe_layer_shell().unwrap_or_else(|| family_has_layer_shell(family))
        } else {
            false
        };

        Self {
            session,
            family,
            current_desktop,
            layer_shell,
        }
    }

    pub fn live_backend(&self) -> LiveBackend {
        if self.session == SessionType::Wayland && self.layer_shell {
            LiveBackend::Mpvpaper
        } else if self.session == SessionType::X11 && xwinwrap_available() {
            LiveBackend::X11Xwinwrap
        } else {
            LiveBackend::Static
        }
    }

    pub fn supports_live(&self) -> bool {
        self.live_backend() != LiveBackend::Static
    }

    pub fn static_setter(&self) -> StaticSetter {
        match self.family {
            DesktopFamily::Kde => StaticSetter::Kde,
            DesktopFamily::Gnome | DesktopFamily::Budgie => StaticSetter::Gnome,
            DesktopFamily::Xfce => StaticSetter::Xfce,
            DesktopFamily::Cinnamon => StaticSetter::Cinnamon,
            DesktopFamily::Mate => StaticSetter::Mate,
            DesktopFamily::Lxqt => StaticSetter::Lxqt,
            DesktopFamily::Cosmic => StaticSetter::Cosmic,
            DesktopFamily::Sway
            | DesktopFamily::Hyprland
            | DesktopFamily::River
            | DesktopFamily::Wayfire
            | DesktopFamily::Labwc
            | DesktopFamily::Niri
            | DesktopFamily::Wlroots => StaticSetter::Swaybg,
            DesktopFamily::X11 | DesktopFamily::Unknown => {
                if self.session == SessionType::X11 {
                    StaticSetter::X11
                } else {
                    StaticSetter::None
                }
            }
        }
    }

    pub fn family_name(&self) -> &'static str {
        match self.family {
            DesktopFamily::Cosmic => "COSMIC",
            DesktopFamily::Kde => "KDE Plasma",
            DesktopFamily::Gnome => "GNOME",
            DesktopFamily::Hyprland => "Hyprland",
            DesktopFamily::Sway => "Sway",
            DesktopFamily::River => "River",
            DesktopFamily::Wayfire => "Wayfire",
            DesktopFamily::Labwc => "Labwc",
            DesktopFamily::Niri => "Niri",
            DesktopFamily::Xfce => "Xfce",
            DesktopFamily::Cinnamon => "Cinnamon",
            DesktopFamily::Mate => "MATE",
            DesktopFamily::Lxqt => "LXQt",
            DesktopFamily::Budgie => "Budgie",
            DesktopFamily::Wlroots => "Wayland (wlroots)",
            DesktopFamily::X11 => "X11",
            DesktopFamily::Unknown => "Linux",
        }
    }

    pub fn session_name(&self) -> &'static str {
        match self.session {
            SessionType::Wayland => "Wayland",
            SessionType::X11 => "X11",
            SessionType::Unknown => "unknown",
        }
    }

    pub fn backend_name(&self) -> &'static str {
        match self.live_backend() {
            LiveBackend::Mpvpaper => "mpvpaper (layer-shell)",
            LiveBackend::X11Xwinwrap => "xwinwrap + mpv",
            LiveBackend::Static => "static wallpapers",
        }
    }

    pub fn static_setter_name(&self) -> &'static str {
        match self.static_setter() {
            StaticSetter::Kde => "KDE Plasma",
            StaticSetter::Gnome => "GNOME",
            StaticSetter::Xfce => "Xfce",
            StaticSetter::Cinnamon => "Cinnamon",
            StaticSetter::Mate => "MATE",
            StaticSetter::Lxqt => "LXQt",
            StaticSetter::Cosmic => "COSMIC",
            StaticSetter::Swaybg => "swaybg / wlroots",
            StaticSetter::X11 => "xwallpaper / feh",
            StaticSetter::None => "none",
        }
    }

    /// External commands required by the selected live backend.
    pub fn live_requirements(&self) -> &'static [&'static str] {
        match self.live_backend() {
            // mpvpaper links libmpv directly; the mpv CLI is not required.
            LiveBackend::Mpvpaper => &["mpvpaper"],
            LiveBackend::X11Xwinwrap => &["xwinwrap", "mpv"],
            LiveBackend::Static => &[],
        }
    }

    pub fn missing_live_commands(&self) -> Vec<&'static str> {
        self.live_requirements()
            .iter()
            .copied()
            .filter(|cmd| !command_exists(cmd))
            .collect()
    }

    /// Human readable one-liner used in About/Settings and `flux status`.
    pub fn summary(&self) -> String {
        format!(
            "{} · {} · {}",
            self.family_name(),
            self.session_name(),
            self.backend_name()
        )
    }
}

fn detect_session() -> SessionType {
    if let Ok(kind) = std::env::var("XDG_SESSION_TYPE") {
        let kind = kind.to_lowercase();
        if kind == "wayland" {
            return SessionType::Wayland;
        }
        if kind == "x11" {
            return SessionType::X11;
        }
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        SessionType::Wayland
    } else if std::env::var_os("DISPLAY").is_some() {
        SessionType::X11
    } else {
        SessionType::Unknown
    }
}

fn detect_family(normalized: &str, session: SessionType) -> DesktopFamily {
    // XDG_CURRENT_DESKTOP can be a colon separated list ("ubuntu:GNOME").
    let has = |needle: &str| normalized.split(':').any(|part| part.contains(needle));

    if has("cosmic") {
        DesktopFamily::Cosmic
    } else if has("kde") || has("plasma") {
        DesktopFamily::Kde
    } else if has("hyprland") {
        DesktopFamily::Hyprland
    } else if has("sway") {
        DesktopFamily::Sway
    } else if has("river") {
        DesktopFamily::River
    } else if has("wayfire") {
        DesktopFamily::Wayfire
    } else if has("labwc") {
        DesktopFamily::Labwc
    } else if has("niri") {
        DesktopFamily::Niri
    } else if has("xfce") {
        DesktopFamily::Xfce
    } else if has("cinnamon") {
        DesktopFamily::Cinnamon
    } else if has("mate") {
        DesktopFamily::Mate
    } else if has("lxqt") {
        DesktopFamily::Lxqt
    } else if has("budgie") {
        DesktopFamily::Budgie
    } else if has("gnome") || has("unity") || has("pantheon") || has("elementary") {
        DesktopFamily::Gnome
    } else {
        match session {
            SessionType::Wayland => DesktopFamily::Wlroots,
            SessionType::X11 => DesktopFamily::X11,
            SessionType::Unknown => DesktopFamily::Unknown,
        }
    }
}

fn family_has_layer_shell(family: DesktopFamily) -> bool {
    matches!(
        family,
        DesktopFamily::Cosmic
            | DesktopFamily::Kde
            | DesktopFamily::Hyprland
            | DesktopFamily::Sway
            | DesktopFamily::River
            | DesktopFamily::Wayfire
            | DesktopFamily::Labwc
            | DesktopFamily::Niri
            | DesktopFamily::Wlroots
    )
}

/// Connects to the running Wayland compositor and checks whether the
/// `zwlr_layer_shell_v1` global is advertised. Returns `None` when the
/// connection could not be established (for example inside a sandbox).
fn probe_layer_shell() -> Option<bool> {
    use wayland_client::globals::{registry_queue_init, GlobalListContents};
    use wayland_client::protocol::wl_registry;
    use wayland_client::{Connection, Dispatch, QueueHandle};

    struct State;

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
        fn event(
            _: &mut Self,
            _: &wl_registry::WlRegistry,
            _: wl_registry::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    let conn = Connection::connect_to_env().ok()?;
    let (globals, _queue) = registry_queue_init::<State>(&conn).ok()?;
    let found = globals
        .contents()
        .clone_list()
        .iter()
        .any(|global| global.interface == "zwlr_layer_shell_v1");
    Some(found)
}

fn xwinwrap_available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| command_exists("xwinwrap") && command_exists("mpv"))
}

pub fn command_exists(name: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {} >/dev/null 2>&1", name))
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_returns_consistent_values() {
        let env = DesktopEnv::detect();
        // Should never panic and always provide a printable summary.
        assert!(!env.family_name().is_empty());
        assert!(!env.session_name().is_empty());
        assert!(!env.backend_name().is_empty());
        assert!(env.summary().contains(env.family_name()));
    }

    #[test]
    fn test_family_detection_priority() {
        assert_eq!(detect_family("kde", SessionType::Wayland), DesktopFamily::Kde);
        assert_eq!(detect_family("ubuntu:gnome", SessionType::Wayland), DesktopFamily::Gnome);
        assert_eq!(detect_family("hyprland", SessionType::Wayland), DesktopFamily::Hyprland);
        assert_eq!(detect_family("cosmic", SessionType::Wayland), DesktopFamily::Cosmic);
        assert_eq!(detect_family("xfce", SessionType::X11), DesktopFamily::Xfce);
        assert_eq!(detect_family("", SessionType::X11), DesktopFamily::X11);
    }

    #[test]
    fn test_static_setter_for_families() {
        let mut env = DesktopEnv::detect();
        env.session = SessionType::Wayland;
        env.family = DesktopFamily::Kde;
        assert_eq!(env.static_setter(), StaticSetter::Kde);
        env.family = DesktopFamily::Gnome;
        assert_eq!(env.static_setter(), StaticSetter::Gnome);
        env.family = DesktopFamily::Sway;
        assert_eq!(env.static_setter(), StaticSetter::Swaybg);
    }
}
