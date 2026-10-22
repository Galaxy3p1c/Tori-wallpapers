use crate::config::Config;
use crate::engine::{detect_outputs, WallpaperEngine};
use crate::scanner::scan_directories;
use crate::theme::apply_system_theme;
use std::path::{Path, PathBuf};

pub fn is_pure_cli(args: &[String]) -> bool {
    if args.len() <= 1 {
        return false;
    }
    matches!(
        args[1].as_str(),
        "status" | "help" | "--help" | "-h" | "version" | "--version" | "-v" | "-V" || "mode" | "theme-mode"
    )
}

pub fn handle_pure_cli(args: &[String]) {
    if args.len() <= 1 {
        return;
    }
    match args[1].as_str() {
        "status" => cmd_status(),
        "help" | "--help" | "-h" => print_help(),
        "version" | "--version" | "-v" | "-V" => {
            println!("Flux Live Wallpaper v{}", env!("CARGO_PKG_VERSION"));
        }
        "update" => cmd_update(),
        _ => {}
    }
}

pub fn parse_flags(args: &[String]) -> (bool, Option<String>, Vec<String>) {
    if args.len() <= 1 {
        return (false, None, Vec::new());
    }

    match args[1].as_str() {
        "gui" => (false, None, Vec::new()),
        "--hidden" | "--daemon" | "-d" => (true, None, Vec::new()),
        "switcher" | "hud" | "menu" => (true, Some("switcher".into()), Vec::new()),
        "next" => (true, Some("next".into()), Vec::new()),
        "prev" => (true, Some("prev".into()), Vec::new()),
        "stop" => (true, Some("stop".into()), Vec::new()),
        "toggle-pause" | "pause" => (true, Some("toggle-pause".into()), Vec::new()),
        "apply" => {
            if args.len() >= 3 {
                let target = resolve_path(&args[2]);
                if !target.exists() {
                    eprintln!("Error: El archivo '{}' no existe.", target.display());
                    std::process::exit(1);
                }
                if !target.is_file() {
                    eprintln!("Error: '{}' es un directorio o no es un archivo regular.", target.display());
                    std::process::exit(1);
                }
                let ext = target.extension().and_then(|e| e.to_str()).unwrap_or_default();
                if !crate::scanner::is_supported_wallpaper_ext(ext) {
                    eprintln!("Error: El formato '.{}' no es compatible. Formatos soportados: mp4, mkv, webm, mov, avi, png, jpg, jpeg, webp, gif.", ext);
                    std::process::exit(1);
                }
                (true, Some("apply".into()), vec![target.to_string_lossy().to_string()])
            } else {
                eprintln!("Uso: flux apply <ruta_al_video_o_imagen>");
                std::process::exit(1);
            }
        }
        other => {
            let p = Path::new(other);
            if p.exists() && p.is_file() {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
                if crate::scanner::is_supported_wallpaper_ext(ext) {
                    let target = resolve_path(other);
                    (true, Some("apply".into()), vec![target.to_string_lossy().to_string()])
                } else {
                    eprintln!("Comando desconocido: '{}'. Ejecuta 'flux help' para ver opciones.", other);
                    std::process::exit(1);
                }
            } else {
                eprintln!("Comando desconocido: '{}'. Ejecuta 'flux help' para ver opciones.", other);
                std::process::exit(1);
            }
        }
    }
}

fn resolve_path(p_str: &str) -> PathBuf {
    let p = PathBuf::from(p_str);
    if p.is_relative() {
        std::env::current_dir().unwrap_or_default().join(&p)
    } else {
        p
    }
}

#[allow(dead_code)]
fn cmd_next() {
    let mut config = Config::load();
    let videos = scan_directories(&config.dirs, &config.custom_videos);
    if videos.is_empty() {
        println!("No se encontraron fondos de pantalla configurados.");
        return;
    }

    let pool: Vec<_> = if config.rotation_only_favorites {
        let favs: Vec<_> = videos.iter().filter(|v| config.is_favorite(&v.path.to_string_lossy())).collect();
        if favs.is_empty() {
            videos.iter().collect()
        } else {
            favs
        }
    } else {
        videos.iter().collect()
    };

    let next_idx = if config.order == "random" {
        (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as usize) % pool.len()
    } else {
        (config.seq_index + 1) % pool.len()
    };

    config.seq_index = next_idx;
    let video = pool[next_idx];
    let output = if config.output.is_empty() { "*".into() } else { config.output.clone() };
    let scaling = config.scaling.get(&output).cloned().unwrap_or_else(|| "fit".into());

    let mut engine = WallpaperEngine::new();
    let path_str = video.path.to_string_lossy().to_string();
    if let Ok(pid) = engine.set_wallpaper(&output, &path_str, &scaling, config.mute, config.volume, &config.hwdec, config.auto_pause, &config.gpu_preference) {
        config.wallpapers.insert(output.clone(), path_str.clone());
        config.current = Some(path_str.clone());
        let _ = config.save();

        if config.auto_theme || config.theme_mode != crate::config::ThemeMode::Manual {
            if let Some(thumb) = &video.thumb_path {
                apply_system_theme(thumb, config.auto_theme, config.theme_mode);
            }
        }

        println!("✨ Flux: Fondo cambiado a '{}' (PID: {})", video.name, pid);
    } else {
        eprintln!("Error al cambiar el fondo con mpvpaper.");
    }
}

#[allow(dead_code)]
fn cmd_prev() {
    let mut config = Config::load();
    let videos = scan_directories(&config.dirs, &config.custom_videos);
    if videos.is_empty() {
        println!("No se encontraron fondos de pantalla configurados.");
        return;
    }

    let pool: Vec<_> = if config.rotation_only_favorites {
        let favs: Vec<_> = videos.iter().filter(|v| config.is_favorite(&v.path.to_string_lossy())).collect();
        if favs.is_empty() {
            videos.iter().collect()
        } else {
            favs
        }
    } else {
        videos.iter().collect()
    };

    let prev_idx = if config.seq_index == 0 || config.seq_index >= pool.len() {
        pool.len() - 1
    } else {
        config.seq_index - 1
    };

    config.seq_index = prev_idx;
    let video = pool[prev_idx];
    let output = if config.output.is_empty() { "*".into() } else { config.output.clone() };
    let scaling = config.scaling.get(&output).cloned().unwrap_or_else(|| "fit".into());

    let mut engine = WallpaperEngine::new();
    let path_str = video.path.to_string_lossy().to_string();
    if let Ok(pid) = engine.set_wallpaper(&output, &path_str, &scaling, config.mute, config.volume, &config.hwdec, config.auto_pause, &config.gpu_preference) {
        config.wallpapers.insert(output.clone(), path_str.clone());
        config.current = Some(path_str.clone());
        let _ = config.save();

        if config.auto_theme || config.theme_mode != crate::config::ThemeMode::Manual {
            if let Some(thumb) = &video.thumb_path {
                apply_system_theme(thumb, config.auto_theme, config.theme_mode);
            }
        }

        println!("✨ Flux: Fondo anterior activado: '{}' (PID: {})", video.name, pid);
    }
}

#[allow(dead_code)]
fn cmd_stop() {
    let mut engine = WallpaperEngine::new();
    engine.stop_all();
    let mut config = Config::load();
    config.wallpapers.clear();
    config.current = None;
    let _ = config.save();
    println!("⏹ Flux: Fondo animado detenido.");
}

#[allow(dead_code)]
fn cmd_toggle_pause() {
    let pids = crate::engine::mpvpaper::find_mpvpaper_pids();
    if pids.is_empty() {
        println!("No hay ningún fondo de mpvpaper ejecutándose.");
        return;
    }

    let mut engine = WallpaperEngine::new();
    let is_paused = engine.toggle_pause();
    if is_paused {
        println!("⏸ Flux: Fondo pausado (0% GPU/CPU).");
    } else {
        println!("▶ Flux: Fondo reanudado.");
    }
}

#[allow(dead_code)]
fn cmd_apply(path_arg: &str) {
    let p = PathBuf::from(path_arg);
    let full_path = if p.is_relative() {
        std::env::current_dir().unwrap_or_default().join(&p)
    } else {
        p
    };

    if !full_path.exists() {
        eprintln!("Error: El archivo '{}' no existe.", full_path.display());
        return;
    }

    if !full_path.is_file() {
        eprintln!("Error: '{}' es un directorio o no es un archivo regular.", full_path.display());
        return;
    }

    let ext = full_path.extension().and_then(|e| e.to_str()).unwrap_or_default();
    if !crate::scanner::is_supported_wallpaper_ext(ext) {
        eprintln!("Error: El formato '.{}' no es compatible. Formatos soportados: mp4, mkv, webm, mov, avi, png, jpg, jpeg, webp, gif.", ext);
        return;
    }

    let mut config = Config::load();
    let outputs = detect_outputs();
    let output = outputs.first().map(|o| o.name.clone()).unwrap_or_else(|| "*".into());
    let scaling = config.scaling.get(&output).cloned().unwrap_or_else(|| "fit".into());

    let mut engine = WallpaperEngine::new();
    let path_str = full_path.to_string_lossy().to_string();

    match engine.set_wallpaper(&output, &path_str, &scaling, config.mute, config.volume, &config.hwdec, config.auto_pause, &config.gpu_preference) {
        Ok(pid) => {
            config.wallpapers.insert(output.clone(), path_str.clone());
            config.current = Some(path_str.clone());
            if !config.custom_videos.contains(&path_str) {
                config.custom_videos.push(path_str.clone());
            }
            let _ = config.save();

            let thumb = crate::scanner::thumbs::thumb_path_for_video(&full_path);
            if thumb.exists() && (config.auto_theme || config.theme_mode != crate::config::ThemeMode::Manual) {
                apply_system_theme(&thumb, config.auto_theme, config.theme_mode);
            }

            println!("✨ Flux: Fondo aplicado exitosamente (PID: {}) -> {}", pid, full_path.display());
        }
        Err(e) => {
            eprintln!("Error al aplicar fondo: {}", e);
        }
    }
}

fn cmd_status() {
    let config = Config::load();
    println!("🌌 Flux Live Wallpaper — Estado del Sistema");
    println!("──────────────────────────────────────────");

    let desktop = crate::desktop::DesktopEnv::get();
    println!("Escritorio:            {} ({})", desktop.family_name(), desktop.session_name());
    if !desktop.current_desktop.is_empty() {
        println!("Entorno detectado:     {}", desktop.current_desktop);
    }
    println!("Backend de fondos:     {}", desktop.backend_name());
    println!("Fondos estáticos:      {}", desktop.static_setter_name());
    println!("Soporte live:          {}", if desktop.supports_live() { "Sí" } else { "No (solo imágenes estáticas)" });

    // Runtime engine health check (only meaningful for live backends)
    if !desktop.supports_live() {
        println!("Motor multimedia:      — (no se usa en este escritorio)");
    } else {
    let health = crate::engine::mpvpaper::check_engine_health();
    match &health {
        crate::engine::mpvpaper::EngineHealth::Ready => {
            println!("Motor multimedia:      Listo ({})", desktop.backend_name());
        }
        crate::engine::mpvpaper::EngineHealth::MissingBinary => {
            let (distro, cmd) = crate::engine::mpvpaper::detect_distro_command();
            println!(
                "Motor multimedia:      ⚠️  Faltan: {}",
                desktop.missing_live_commands().join(", ")
            );
            println!("                       En {}: {}", distro, cmd);
            if desktop.missing_live_commands().contains(&"mpvpaper") {
                println!("                       mpvpaper: usa el instalador de Flux (incluye el binario)");
                println!("                       o compílalo: https://github.com/GhostNaN/mpvpaper");
            }
            if desktop.missing_live_commands().contains(&"xwinwrap") {
                println!("                       xwinwrap: https://github.com/ujjwal96/xwinwrap");
            }
        }
        crate::engine::mpvpaper::EngineHealth::MissingLibrary(_) => {
            let (distro, cmd) = crate::engine::mpvpaper::detect_distro_command();
            println!("Motor multimedia:      ⚠️  Falta librería multimedia (libmpv)");
            println!("                       👉 En {}: {}", distro, cmd);
        }
        crate::engine::mpvpaper::EngineHealth::ExecutionError(err) => {
            println!("Motor multimedia:      ⚠️  Error de verificación: {}", err);
        }
    }
    }

    // Check actual running processes
    let pids = crate::engine::mpvpaper::find_engine_pids();
    if !pids.is_empty() {
        let paused_count = pids.iter().filter(|&&pid| crate::engine::mpvpaper::is_pid_stopped(pid)).count();
        if paused_count == pids.len() {
            println!("Estado de ejecución:   ⏸  Pausado (0% CPU/GPU, PIDs: {:?})", pids);
        } else {
            println!("Estado de ejecución:   ▶  En reproducción (PIDs: {:?})", pids);
        }
    } else {
        println!("Estado de ejecución:   ⏹  Detenido (Sin procesos mpvpaper activos)");
    }

    if let Some(curr) = &config.current {
        println!("Fondo configurado:     {}", curr);
    } else {
        println!("Fondo configurado:     Ninguno");
    }

    println!("Pantallas configuradas:");
    for (out, wall) in &config.wallpapers {
        let sc = config.scaling.get(out).map(|s| s.as_str()).unwrap_or("fit");
        println!("  • {}: {} (Escala: {})", out, wall, sc);
    }
    let pool_str = if config.rotation_only_favorites {
        format!("Solo favoritos [{}]", config.favorites.len())
    } else {
        "Toda la biblioteca".to_string()
    };
    println!("Rotación de fondos:    {} ({}, {}, cada {} min)",
        if config.rotation { "Activada" } else { "Desactivada" },
        pool_str,
        if config.order == "random" { "Aleatorio" } else { "Secuencial" },
        config.interval
    );
    println!("Auto-Tema del sistema: {}", if config.auto_theme { "Activado" } else { "Desactivado" });
    let mode_str = match config.theme_mode {
        crate::config::ThemeMode::Auto => "Automático (dinámico según luminancia)",
        crate::config::ThemeMode::Dark => "Oscuro (Fijo y persistente)",
        crate::config::ThemeMode::Light => "Claro (Fijo y persistente)",
        crate::config::ThemeMode::Manual => "Sin alterar (Del sistema)",
    };
    println!("Modo de apariencia:    {}", mode_str);
    println!("Silenciado:            {}", if config.mute { "Sí" } else { "No" });
    println!("Volumen:               {}%", config.volume);
    println!("Aceleración GPU:       {}", config.hwdec);
    println!("Preferencia GPU:       {}", config.gpu_preference);
    println!("Inicio automático:     {}", if WallpaperEngine::is_autostart_enabled() { "Activado" } else { "Desactivado" });
}

            return;
        }
    };

    rt.block_on(async {
        let client = reqwest::Client::builder()
            .user_agent("Flux-Updater")
            .build()
            .unwrap_or_default();

        match crate::online::updater::check_latest_release(&client).await {
            Ok((latest_tag, notes, _)) => {
                let current_version = format!("v{}", env!("CARGO_PKG_VERSION"));
                let clean_latest = latest_tag.trim_start_matches('v');
                let clean_current = current_version.trim_start_matches('v');

                if crate::online::updater::is_newer_version(clean_latest, clean_current) {
                    println!("🚀 ¡Nueva versión disponible! {} -> {}", current_version, latest_tag);
                    if !notes.trim().is_empty() {
                        println!("\nNotas de la versión:\n{}", notes);
                    }
                } else {
                    println!("✅ Tienes la versión más reciente (v{}).", env!("CARGO_PKG_VERSION"));
                }
            }
            Err(e) => {
                eprintln!("Error al buscar actualizaciones: {}", e);
            }
        }
    });
}

            return;
        }
    };

    rt.block_on(async {
        let client = reqwest::Client::builder()
            .user_agent("Flux-Updater")
            .build()
            .unwrap_or_default();

        let (latest_tag, _, download_url) = match crate::online::updater::check_latest_release(&client).await {
            Ok(res) => res,
            Err(e) => {
                eprintln!("No se pudo consultar actualizaciones: {}", e);
                return;
            }
        };

        let clean_latest = latest_tag.trim_start_matches('v');
        let current_version = env!("CARGO_PKG_VERSION");

        if !crate::online::updater::is_newer_version(clean_latest, current_version) {
            println!("✅ Ya tienes la última versión instalada (v{}).", current_version);
            return;
        }

        let url = match download_url {
            Some(u) => u,
            None => {
                println!("No se encontró un archivo precompilado compatible en la versión {}.", latest_tag);
                println!("Visita https://github.com/Galaxy3p1c/Flux/releases para descargar manualmente.");
                return;
            }
        };

        println!("Descargando versión {} (actual: v{})...", latest_tag, current_version);
        match crate::online::updater::perform_update(&client, &url).await {
            Ok(dest) => {
                println!("🎉 ¡Flux actualizada exitosamente a {}!", latest_tag);
                println!("Ubicación: {}", dest);
            }
            Err(e) => {
                eprintln!("Error al actualizar: {}", e);
            }
        }
    });
}

fn cmd_theme_mode(args: &[String]) {
    if args.len() < 3 {
        let config = Config::load();
        let mode_str = match config.theme_mode {
            crate::config::ThemeMode::Auto => "auto (dinámico según luminancia del fondo)",
            crate::config::ThemeMode::Dark => "dark (oscuro fijo y persistente)",
            crate::config::ThemeMode::Light => "light (claro fijo y persistente)",
            crate::config::ThemeMode::Manual => "manual (sin alterar por Flux)",
        };
        println!("Modo actual de apariencia: {}", mode_str);
        println!("Uso: flux mode <dark|light|auto|manual>");
        return;
    }

    let target_mode = match args[2].to_lowercase().as_str() {
        "dark" | "oscuro" => crate::config::ThemeMode::Dark,
        "light" | "claro" => crate::config::ThemeMode::Light,
        "auto" | "dynamic" | "automatico" | "automático" => crate::config::ThemeMode::Auto,
        "manual" | "system" | "sistema" => crate::config::ThemeMode::Manual,
        other => {
            eprintln!("Error: Modo desconocido '{}'. Opciones disponibles: dark, light, auto, manual", other);
            std::process::exit(1);
        }
    };

    let mut config = Config::load();
    config.theme_mode = target_mode;
    config.auto_dark = target_mode == crate::config::ThemeMode::Auto;
    let _ = config.save();

    match target_mode {
        crate::config::ThemeMode::Dark => crate::theme::apply_system_mode(true),
        crate::config::ThemeMode::Light => crate::theme::apply_system_mode(false),
        crate::config::ThemeMode::Auto => {
            if let Some(cur) = &config.current {
                let p = PathBuf::from(cur);
                let thumb = crate::scanner::thumbs::thumb_path_for_video(&p);
                if thumb.exists() {
                    apply_system_theme(&thumb, config.auto_theme, target_mode);
                } else if crate::scanner::is_supported_wallpaper_ext(p.extension().and_then(|e| e.to_str()).unwrap_or_default()) {
                    apply_system_theme(&p, config.auto_theme, target_mode);
                }
            }
        }
        crate::config::ThemeMode::Manual => {}
    }

    println!("✨ Flux: Modo de apariencia cambiado a {:?}", target_mode);
}

fn print_help() {
    println!("🌌 Flux — Gestor de Fondos Animados para Linux");
    println!("\nUso:");
    println!("  flux                  Abre la interfaz gráfica");
    println!("  flux switcher         Abre el selector rápido de fondos en el centro (HUD)");
    println!("  flux next             Cambia al siguiente fondo de pantalla");
    println!("  flux prev             Regresa al fondo anterior");
    println!("  flux stop             Detiene la reproducción de fondos");
    println!("  flux toggle-pause     Pausa o reanuda la reproducción (0% GPU al pausar)");
    println!("  flux apply <archivo>  Aplica inmediatamente un archivo de video");
    println!("  flux status           Muestra información del fondo y pantallas");
    println!("  flux mode <modo>      Cambia el modo de tema: dark, light, auto, manual");
    println!("  flux --version, -v    Muestra la versión de Flux");
    println!("  flux help             Muestra esta ayuda");
    println!("\nConsejo: asigna 'flux switcher' o 'flux next' a un atajo de teclado en los ajustes de tu escritorio.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_pure_cli() {
        assert_eq!(is_pure_cli(&["flux".into()]), false);
        assert_eq!(is_pure_cli(&["flux".into(), "gui".into()]), false);
        assert_eq!(is_pure_cli(&["flux".into(), "--hidden".into()]), false);
        assert_eq!(is_pure_cli(&["flux".into(), "next".into()]), false);
        assert_eq!(is_pure_cli(&["flux".into(), "help".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "--help".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "-h".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "version".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "-v".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "status".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "mode".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "theme-mode".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "check-update".into()]), true);
        assert_eq!(is_pure_cli(&["flux".into(), "update".into()]), true);
    }

    #[test]
    fn test_parse_flags() {
        let (hidden, action, args) = parse_flags(&["flux".into()]);
        assert_eq!(hidden, false);
        assert_eq!(action, None);
        assert!(args.is_empty());

        let (hidden, action, _) = parse_flags(&["flux".into(), "--hidden".into()]);
        assert_eq!(hidden, true);
        assert_eq!(action, None);

        let (hidden, action, _) = parse_flags(&["flux".into(), "next".into()]);
        assert_eq!(hidden, true);
        assert_eq!(action, Some("next".into()));

        let (hidden, action, _) = parse_flags(&["flux".into(), "toggle-pause".into()]);
        assert_eq!(hidden, true);
        assert_eq!(action, Some("toggle-pause".into()));

        let (hidden, action, _) = parse_flags(&["flux".into(), "switcher".into()]);
        assert_eq!(hidden, true);
        assert_eq!(action, Some("switcher".into()));

        let (hidden, action, _) = parse_flags(&["flux".into(), "stop".into()]);
        assert_eq!(hidden, true);
        assert_eq!(action, Some("stop".into()));
    }

    #[test]
    fn test_is_newer_version() {
        use crate::online::updater::is_newer_version;
        assert_eq!(is_newer_version("1.1.1", "1.1.0"), true);
        assert_eq!(is_newer_version("v1.1.1", "v1.1.0"), true);
        assert_eq!(is_newer_version("1.2.0", "1.1.9"), true);
        assert_eq!(is_newer_version("2.0.0", "1.99.99"), true);
        assert_eq!(is_newer_version("1.1.0", "1.1.1"), false);
        assert_eq!(is_newer_version("1.1.0", "1.1.0"), false);
        assert_eq!(is_newer_version("v1.1.0", "v1.1.0"), false);
    }
}
