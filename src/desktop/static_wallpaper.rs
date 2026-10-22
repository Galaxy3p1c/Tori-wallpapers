//! Native static wallpaper setters used when live playback is not available
//! (GNOME Wayland, images on GNOME, X11 without xwinwrap…).
//!
//! Every desktop exposes a different command-line interface, so this module
//! centralises all of them behind [`set_static_wallpaper`].

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::env::{command_exists, DesktopEnv, StaticSetter};

/// Applies `path` as the desktop background using the native setter for the
/// current desktop environment.
pub fn set_static_wallpaper(path: &Path, output: Option<&str>) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("Wallpaper file does not exist: {}", path.display()));
    }

    let env = DesktopEnv::get();
    let path_str = path.to_string_lossy().to_string();

    match env.static_setter() {
        StaticSetter::Kde => {
            run_cmd("plasma-apply-wallpaperimage", &[path_str.as_str()])?;
            Ok(())
        }
        StaticSetter::Gnome => set_gnome_wallpaper(&path_str),
        StaticSetter::Xfce => set_xfce_wallpaper(&path_str),
        StaticSetter::Cinnamon => {
            run_gsettings("org.cinnamon.desktop.background", "picture-uri", &file_uri(&path_str))?;
            Ok(())
        }
        StaticSetter::Mate => {
            run_gsettings("org.mate.background", "picture-filename", &path_str)?;
            Ok(())
        }
        StaticSetter::Lxqt => {
            run_cmd("pcmanfm-qt", &["--set-wallpaper", path_str.as_str()])?;
            Ok(())
        }
        StaticSetter::Cosmic => Err(
            "COSMIC does not expose a static wallpaper CLI. Install mpvpaper to enable wallpapers on COSMIC."
                .into(),
        ),
        StaticSetter::Swaybg => set_swaybg(&path_str),
        StaticSetter::X11 => set_x11_wallpaper(&path_str, output),
        StaticSetter::None => Err(
            "No static wallpaper backend was detected for this desktop. Install mpvpaper (Wayland layer-shell) or xwinwrap (X11)."
                .into(),
        ),
    }
}

fn set_gnome_wallpaper(path: &str) -> Result<(), String> {
    let uri = file_uri(path);
    // `picture-uri` is supported since GNOME 2 and is the safest baseline.
    run_gsettings("org.gnome.desktop.background", "picture-uri", &uri)?;
    // Dark variant (GNOME 42+). Ignore failures on older schemas.
    let _ = run_gsettings("org.gnome.desktop.background", "picture-uri-dark", &uri);
    Ok(())
}

fn set_xfce_wallpaper(path: &str) -> Result<(), String> {
    let list = Command::new("xfconf-query")
        .args(["-c", "xfce4-desktop", "-l"])
        .output()
        .map_err(|e| format!("xfconf-query not available: {}", e))?;

    if !list.status.success() {
        return Err("xfconf-query could not list xfce4-desktop properties".into());
    }

    // Xfce 4.20 uses per-workspace properties such as
    // /backdrop/screen0/monitorVirtual-1/workspace0/last-image, while older
    // versions use /backdrop/screen0/monitor0/last-image.  Collect every
    // backdrop root, including those that currently only expose color-style.
    let mut roots: Vec<String> = Vec::new();
    for prop in String::from_utf8_lossy(&list.stdout).lines() {
        let prop = prop.trim();
        let root = if let Some(idx) = prop.find("/workspace") {
            // Include the workspaceN component itself.
            let tail = &prop[idx + 1..];
            let ws_len = tail.find('/').map(|i| i).unwrap_or(tail.len());
            Some(prop[..idx + 1 + ws_len].to_string())
        } else if let Some(idx) = prop.find("/monitor") {
            let tail = &prop[idx + 1..];
            let mon_len = tail.find('/').map(|i| i).unwrap_or(tail.len());
            Some(prop[..idx + 1 + mon_len].to_string())
        } else {
            None
        };

        if let Some(root) = root {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
    }

    if roots.is_empty() {
        return Err("No XFCE desktop backdrop was found to update".into());
    }

    let mut applied = false;
    for root in roots {
        // `last-image` is the image xfdesktop actually renders. `image-path`
        // is the configured source; updating both keeps the settings dialog
        // and the live desktop in sync. `image-show` must be enabled and
        // style 5 means zoomed/fill.
        let last_image = format!("{}/last-image", root);
        let image_path = format!("{}/image-path", root);
        let image_show = format!("{}/image-show", root);
        let image_style = format!("{}/image-style", root);

        let ok = xfconf_set(&last_image, path, "string")
            | xfconf_set(&image_path, path, "string")
            | xfconf_set(&image_show, "true", "bool")
            | xfconf_set(&image_style, "5", "int");
        applied |= ok;
    }

    if applied {
        // Ask a running xfdesktop instance to repaint. Harmless if it is not
        // running (some Xfce setups use another root-pixmap daemon).
        let _ = Command::new("xfdesktop")
            .arg("--reload")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        Ok(())
    } else {
        Err("Could not update the XFCE backdrop properties".into())
    }
}

/// Writes an xfconf property, creating it with the given type when it does not
/// exist yet. Returns true when the property was written.
fn xfconf_set(prop: &str, value: &str, ty: &str) -> bool {
    let existing = Command::new("xfconf-query")
        .args(["-c", "xfce4-desktop", "-p", prop, "-s", value])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if existing {
        return true;
    }

    Command::new("xfconf-query")
        .args([
            "-c", "xfce4-desktop", "-p", prop, "-n", "-t", ty, "-s", value,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn set_swaybg(path: &str) -> Result<(), String> {
    if !command_exists("swaybg") {
        return Err(
            "swaybg is required to set wallpapers on this Wayland compositor (install the 'swaybg' package)."
                .into(),
        );
    }

    kill_previous_static_process();

    let mut cmd = Command::new("swaybg");
    cmd.args(["-i", path, "-m", "fill"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    spawn_detached(&mut cmd, STATIC_PID_FILE)?;
    Ok(())
}

fn set_x11_wallpaper(path: &str, output: Option<&str>) -> Result<(), String> {
    if command_exists("xwallpaper") {
        let mut cmd = Command::new("xwallpaper");
        if let Some(name) = output.filter(|name| *name != "*") {
            cmd.args(["--output", name, "--zoom", path]);
        } else {
            cmd.args(["--zoom", path]);
        }
        return run_status(&mut cmd);
    }

    if command_exists("feh") {
        let mut cmd = Command::new("feh");
        cmd.args(["--bg-fill", path]);
        return run_status(&mut cmd);
    }

    if command_exists("hsetroot") {
        let mut cmd = Command::new("hsetroot");
        cmd.args(["-fill", path]);
        return run_status(&mut cmd);
    }

    if command_exists("nitrogen") {
        let mut cmd = Command::new("nitrogen");
        cmd.args(["--set-zoom-fill", "--save", path]);
        return run_status(&mut cmd);
    }

    Err(
        "No X11 wallpaper setter found. Install 'feh', 'xwallpaper' or 'hsetroot', or install 'xwinwrap' + 'mpv' for live wallpapers."
            .into(),
    )
}

/// Extracts a representative frame from a video so it can be used as a static
/// wallpaper on desktops without layer-shell support (GNOME on Wayland).
pub fn video_poster_frame(video: &Path) -> Result<PathBuf, String> {
    if !command_exists("ffmpeg") {
        return Err(
            "ffmpeg is required to extract a static frame from videos on desktops without live wallpaper support."
                .into(),
        );
    }

    let dir = frames_cache_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create frame cache {}: {}", dir.display(), e))?;

    let hash = file_hash(video);
    let out = dir.join(format!("{}.jpg", hash));
    if out.exists() {
        return Ok(out);
    }

    let out_str = out.to_string_lossy().to_string();
    let video_str = video.to_string_lossy().to_string();

    // Try one second in, then fall back to the very first frame for very
    // short clips. Scale down huge videos to keep memory usage sane.
    let mut attempts = vec!["1", "0"];
    let mut last_error = String::new();
    while let Some(seek) = attempts.pop() {
        let status = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-ss",
                seek,
                "-i",
                &video_str,
                "-frames:v",
                "1",
                "-vf",
                "scale='min(3840,iw)':-2",
                "-q:v",
                "3",
                "-y",
                &out_str,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output();

        match status {
            Ok(result) if result.status.success() && out.exists() => return Ok(out),
            Ok(result) => last_error = String::from_utf8_lossy(&result.stderr).to_string(),
            Err(e) => last_error = e.to_string(),
        }
    }

    Err(format!(
        "Could not extract a frame from {}: {}",
        video.display(),
        last_error.trim()
    ))
}

fn frames_cache_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("flux").join("frames");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".cache/flux/frames")
}

fn file_hash(path: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);
    if let Ok(meta) = std::fs::metadata(path) {
        meta.len().hash(&mut hasher);
        if let Ok(modified) = meta.modified() {
            if let Ok(duration) = modified.duration_since(std::time::UNIX_EPOCH) {
                duration.as_secs().hash(&mut hasher);
            }
        }
    }
    format!("{:016x}", hasher.finish())
}

fn file_uri(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len() + 8);
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'~'
            | b'/'
            | b':' => encoded.push(byte as char),
            _ => encoded.push_str(&format!("%{:02X}", byte)),
        }
    }
    if encoded.starts_with('/') {
        format!("file://{}", encoded)
    } else {
        format!("file:///{}", encoded)
    }
}

fn run_gsettings(schema: &str, key: &str, value: &str) -> Result<(), String> {
    if !command_exists("gsettings") {
        return Err("gsettings is not available in this session".into());
    }
    let status = Command::new("gsettings")
        .args(["set", schema, key, value])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("gsettings failed: {}", e))?;

    if status.status.success() {
        Ok(())
    } else {
        Err(format!(
            "gsettings set {}.{} failed: {}",
            schema,
            key,
            String::from_utf8_lossy(&status.stderr).trim()
        ))
    }
}

fn run_cmd(program: &str, args: &[&str]) -> Result<(), String> {
    if !command_exists(program) {
        return Err(format!("{} is not installed", program));
    }
    let mut cmd = Command::new(program);
    cmd.args(args);
    run_status(&mut cmd)
}

fn run_status(cmd: &mut Command) -> Result<(), String> {
    let output = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Could not run {:?}: {}", cmd.get_program(), e))?;

    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{:?} exited with {}: {}",
            cmd.get_program(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

const STATIC_PID_FILE: &str = "static_wallpaper.pid";

fn static_pid_path() -> PathBuf {
    let dir = if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        PathBuf::from(runtime).join("flux")
    } else {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
        PathBuf::from(home).join(".cache/flux/run")
    };
    let _ = std::fs::create_dir_all(&dir);
    dir.join(STATIC_PID_FILE)
}

pub fn stop_static_wallpaper() {
    kill_previous_static_process();
}

fn kill_previous_static_process() {
    let pid_path = static_pid_path();
    if let Ok(content) = std::fs::read_to_string(&pid_path) {
        if let Ok(pid) = content.trim().parse::<i32>() {
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
        }
    }
    let _ = std::fs::remove_file(pid_path);
}

fn spawn_detached(cmd: &mut Command, _pid_file_name: &str) -> Result<(), String> {
    use std::os::unix::process::CommandExt;

    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("Could not start static wallpaper process: {}", e))?;
    let _ = std::fs::write(static_pid_path(), format!("{}\n", child.id()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_uri_encodes_spaces_and_hash() {
        assert_eq!(file_uri("/home/user/a b.jpg"), "file:///home/user/a%20b.jpg");
        assert_eq!(file_uri("/home/user/a#b.jpg"), "file:///home/user/a%23b.jpg");
    }

    #[test]
    fn test_file_hash_changes_with_path() {
        assert_ne!(
            file_hash(Path::new("/tmp/flux_a.jpg")),
            file_hash(Path::new("/tmp/flux_b.jpg"))
        );
    }

    #[test]
    fn test_missing_static_wallpaper_errors() {
        let result = set_static_wallpaper(Path::new("/nonexistent/flux.jpg"), None);
        assert!(result.is_err());
    }
}
