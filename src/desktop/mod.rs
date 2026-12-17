//! Cross-desktop integration layer.
//!
//! Tori is no longer tied to COSMIC: this module detects the running
//! session and provides the right wallpaper setters and theming hooks for
//! Wayland layer-shell compositors, X11 and GNOME-like desktops.

pub mod env;
pub mod migrate;
pub mod static_wallpaper;
pub mod theme;
pub mod x11;

pub use env::{DesktopEnv, DesktopFamily, LiveBackend, SessionType};
