//! X11 live wallpaper support through `xwinwrap` + `mpv`.
//!
//! X11 has no layer-shell equivalent, so `xwinwrap` creates an
//! override-redirect window below all others and `mpv` renders into it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Resolves `xwinwrap` even when Tori was launched from a desktop entry whose
/// PATH does not include `~/.local/bin` or `/usr/local/bin`.
pub fn resolve_xwinwrap_binary() -> OsString {
    resolve_binary("xwinwrap")
}

/// Resolves `mpv` so xwinwrap does not depend on the GUI process PATH.
pub fn resolve_mpv_binary() -> OsString {
    resolve_binary("mpv")
}

fn resolve_binary(name: &str) -> OsString {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let sibling = parent.join(name);
            if sibling.is_file() {
                return sibling.into_os_string();
            }
        }
    }

    if let Ok(home) = std::env::var("HOME") {
        let local = PathBuf::from(home).join(".local/bin").join(name);
        if local.is_file() {
            return local.into_os_string();
        }
    }

    for dir in ["/usr/local/bin", "/usr/bin"] {
        let p = Path::new(dir).join(name);
        if p.is_file() {
            return p.into_os_string();
        }
    }

    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let p = dir.join(name);
            if p.is_file() {
                return p.into_os_string();
            }
        }
    }

    name.into()
}

fn binary_available(bin: &OsString) -> bool {
    let path = Path::new(bin);
    if path.components().count() > 1 || path.is_absolute() {
        return path.is_file();
    }
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(path).is_file()))
        .unwrap_or(false)
}

/// Whether the X11 live backend can run in this session.
pub fn xwinwrap_available() -> bool {
    binary_available(&resolve_xwinwrap_binary()) && binary_available(&resolve_mpv_binary())
}

/// Returns the geometry of the given X11 output in `WxH+X+Y` form by parsing
/// `xrandr --query`.
pub fn output_geometry(name: &str) -> Option<String> {
    if name == "*" || name.is_empty() {
        return None;
    }

    let output = Command::new("xrandr").arg("--query").output().ok()?;
    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let mut tokens = line.split_whitespace();
        let Some(first) = tokens.next() else { continue };
        if first != name {
            continue;
        }
        // Example: "HDMI-1 connected primary 1920x1080+0+0 (normal ...)"
        for token in tokens {
            if let Some(geometry) = parse_geometry(token) {
                return Some(geometry);
            }
            if token == "connected" || token == "disconnected" || token == "primary" {
                continue;
            }
            // Stop once the mode/geometry area has been passed.
            if token.starts_with('(') {
                break;
            }
        }
    }
    None
}

fn parse_geometry(token: &str) -> Option<String> {
    // Accept 1920x1080+0+0 and 1920x1080+0-0 (negative offsets).
    let (w, rest) = token.split_once('x')?;
    let split = rest.find(['+', '-'])?;
    let (h, offsets) = rest.split_at(split);

    let valid_number = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let valid_offsets = offsets
        .chars()
        .all(|c| c.is_ascii_digit() || c == '+' || c == '-')
        && offsets.matches('+').count() + offsets.matches('-').count() == 2;

    if valid_number(w) && valid_number(h) && valid_offsets && offsets.starts_with(['+', '-']) {
        return Some(format!("{}x{}{}", w, h, offsets));
    }
    None
}

/// Launches `xwinwrap` with `mpv` embedded in it. `mpv_args` must contain the
/// media options (they are passed straight to mpv), and `socket` is used for
/// later IPC control (pause, volume, new file…).
pub fn spawn_live(
    path: &str,
    output: &str,
    mpv_args: &[String],
    socket: &Path,
) -> std::io::Result<Child> {
    let mut cmd = Command::new(resolve_xwinwrap_binary());

    // A named output gets its exact xrandr geometry. For "*" (all monitors)
    // or an unknown output, xwinwrap's default would be only 512x512, so ask
    // it for a full-screen window instead.
    if let Some(geometry) = output_geometry(output) {
        cmd.args(["-g", &geometry]);
    } else {
        cmd.arg("-fs");
    }

    cmd.args(["-ni", "-b", "-nf", "-ov", "-argb", "--"]);

    // xwinwrap only substitutes an argument that is exactly `WID`, while mpv
    // requires `--wid=<id>` (it rejects `--wid <id>` from the command line).
    // Let xwinwrap replace the literal `WID` argument, then reorder it inside
    // a tiny POSIX shell wrapper before exec'ing mpv.
    cmd.arg("/bin/sh").arg("-c").arg(
        "wid=$1; shift; exec \"$0\" \"--wid=$wid\" \"$@\"",
    );
    cmd.arg(resolve_mpv_binary());
    cmd.arg("WID");

    for arg in mpv_args {
        cmd.arg(arg);
    }
    cmd.arg(format!("--input-ipc-server={}", socket.display()));
    cmd.arg(path);

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                libc::signal(libc::SIGHUP, libc::SIG_IGN);
                Ok(())
            });
        }
    }

    cmd.spawn()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_geometry_positive() {
        assert_eq!(parse_geometry("1920x1080+0+0").as_deref(), Some("1920x1080+0+0"));
        assert_eq!(
            parse_geometry("2560x1440+1920+0").as_deref(),
            Some("2560x1440+1920+0")
        );
    }

    #[test]
    fn test_parse_geometry_invalid() {
        assert_eq!(parse_geometry("connected"), None);
        assert_eq!(parse_geometry("1920x1080"), None);
        assert_eq!(parse_geometry("axb+0+0"), None);
    }
}
