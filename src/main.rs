mod app;
mod cli;
mod config;
mod desktop;
mod engine;
mod i18n;
mod scanner;
mod theme;
mod tray;
mod system;
mod ui;

fn ensure_wayland_display() {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
            for name in &["wayland-1", "wayland-0", "wayland-2"] {
                let p = std::path::Path::new(&runtime_dir).join(name);
                if p.exists() {
                    std::env::set_var("WAYLAND_DISPLAY", name);
                    return;
                }
            }
            if let Ok(entries) = std::fs::read_dir(&runtime_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let fname = entry.file_name();
                    let s = fname.to_string_lossy();
                    if s.starts_with("wayland-") && !s.ends_with(".lock") {
                        std::env::set_var("WAYLAND_DISPLAY", s.as_ref());
                        return;
                    }
                }
            }
        }
    }
}

fn ensure_environment() {
    ensure_wayland_display();
    // Ensure user and local bin directories are in PATH so helper utilities (mpvpaper, ffmpeg) are always found
    if let Ok(home) = std::env::var("HOME") {
        let local_bin = format!("{}/.local/bin", home);
        if let Ok(path) = std::env::var("PATH") {
            if !path.split(':').any(|p| p == local_bin) {
                std::env::set_var("PATH", format!("{}:{}", local_bin, path));
            }
        } else {
            std::env::set_var("PATH", local_bin);
        }
    }
}

fn main() -> cosmic::iced::Result {
    ensure_environment();
    let args: Vec<String> = std::env::args().collect();
    if cli::is_pure_cli(&args) {
        cli::handle_pure_cli(&args);
        return Ok(());
    }

    let (hidden, action, action_args) = cli::parse_flags(&args);
    if let Some(ref act) = action {
        println!("🌌 Tori: Procesando acción '{}'...", act);
    }
    let flags = app::ToriFlags {
        hidden,
        action,
        args: action_args,
    };

    let mut settings = cosmic::app::Settings::default()
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(840.0)
                .min_height(580.0),
        )
        .exit_on_close(false);

    if hidden {
        settings = settings.no_main_window(true);
    }

    let family = desktop::DesktopEnv::get().family;
    let is_cosmic = family == desktop::DesktopFamily::Cosmic;
    let ui = config::Config::load();
    if let Some(app_theme) = theme::app_theme(ui.ui_theme, ui.ui_accent, is_cosmic) {
        settings = settings.theme(app_theme);
    }
    if !is_cosmic {
        settings = settings.default_icon_theme(theme::system_icon_theme(family));
    }

    cosmic::app::run_single_instance::<app::ToriApp>(settings, flags)
}
