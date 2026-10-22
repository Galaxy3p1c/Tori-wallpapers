use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorOutput {
    pub name: String,
    pub description: String,
    pub resolution: String,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

impl MonitorOutput {
    #[allow(dead_code)]
    pub fn aspect_ratio(&self) -> f32 {
        if self.height > 0 {
            self.width as f32 / self.height as f32
        } else {
            16.0 / 9.0
        }
    }
}

pub fn detect_outputs() -> Vec<MonitorOutput> {
    let is_sandboxed = std::path::Path::new("/.flatpak-info").exists()
        || std::env::var_os("FLATPAK_ID").is_some();

    if is_sandboxed {
        return vec![wildcard_output()];
    }

    // Each source is tried in order until one returns at least one monitor.
    let sources: [fn() -> Vec<MonitorOutput>; 5] = [
        outputs_from_cosmic_randr,
        outputs_from_swaymsg,
        outputs_from_wlr_randr_json,
        outputs_from_kscreen_doctor,
        outputs_from_xrandr,
    ];

    for source in sources {
        let outputs = source();
        if !outputs.is_empty() {
            return outputs;
        }
    }

    // Linux sysfs DRM: works on every distro and desktop, including GNOME
    // Wayland where no RandR-style CLI is available.
    let drm_outputs = outputs_from_sysfs();
    if !drm_outputs.is_empty() {
        return drm_outputs;
    }

    // Last resort: ask mpvpaper which outputs it can see.
    let mpv_outputs = outputs_from_mpvpaper();
    if !mpv_outputs.is_empty() {
        return mpv_outputs;
    }

    vec![wildcard_output()]
}

fn wildcard_output() -> MonitorOutput {
    MonitorOutput {
        name: "*".to_string(),
        description: "All Monitors".to_string(),
        resolution: "1920x1080".to_string(),
        width: 1920,
        height: 1080,
        is_primary: true,
    }
}

fn make_output(name: &str, resolution: &str, is_primary: bool) -> MonitorOutput {
    let (width, height) = parse_resolution(resolution);
    MonitorOutput {
        name: name.to_string(),
        description: name.to_string(),
        resolution: if resolution.is_empty() { "Native".into() } else { resolution.to_string() },
        width,
        height,
        is_primary,
    }
}

fn outputs_from_cosmic_randr() -> Vec<MonitorOutput> {
    let Ok(output) = Command::new("cosmic-randr").arg("list").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut outputs = Vec::new();
    let mut current_name = String::new();
    let mut current_res = String::new();
    let mut is_enabled = false;

    for line in stdout.lines() {
        let trimmed = line.trim();
        if line.contains(" (enabled)") {
            if !current_name.is_empty() && is_enabled {
                outputs.push(make_output(&current_name, &current_res, outputs.is_empty()));
            }
            current_name = line.split_whitespace().next().unwrap_or("").to_string();
            current_res.clear();
            is_enabled = true;
        } else if trimmed.contains("(current)") {
            if let Some(res) = trimmed.split_whitespace().next() {
                current_res = res.to_string();
            }
        }
    }

    if !current_name.is_empty() && is_enabled {
        outputs.push(make_output(&current_name, &current_res, outputs.is_empty()));
    }
    outputs
}

fn outputs_from_swaymsg() -> Vec<MonitorOutput> {
    let Ok(output) = Command::new("swaymsg").args(["-t", "get_outputs", "-r"]).output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };

    let mut outputs = Vec::new();
    for item in items {
        if item.get("active").and_then(|v| v.as_bool()) == Some(false) {
            continue;
        }
        let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let mode = item.get("current_mode");
        let width = mode.and_then(|m| m.get("width")).and_then(|v| v.as_u64());
        let height = mode.and_then(|m| m.get("height")).and_then(|v| v.as_u64());
        let resolution = match (width, height) {
            (Some(w), Some(h)) => format!("{}x{}", w, h),
            _ => "Native".to_string(),
        };
        outputs.push(make_output(name, &resolution, outputs.is_empty()));
    }
    outputs
}

fn outputs_from_wlr_randr_json() -> Vec<MonitorOutput> {
    let Ok(output) = Command::new("wlr-randr").arg("--json").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };

    let mut outputs = Vec::new();
    for item in items {
        if item.get("enabled").and_then(|v| v.as_bool()) == Some(false) {
            continue;
        }
        let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let modes = item.get("modes").and_then(|v| v.as_array());
        let current = modes.and_then(|modes| {
            modes.iter().find(|mode| {
                mode.get("current").and_then(|v| v.as_bool()) == Some(true)
            })
        });
        let resolution = current
            .and_then(|mode| {
                let w = mode.get("width").and_then(|v| v.as_u64())?;
                let h = mode.get("height").and_then(|v| v.as_u64())?;
                Some(format!("{}x{}", w, h))
            })
            .unwrap_or_else(|| "Native".to_string());
        outputs.push(make_output(name, &resolution, outputs.is_empty()));
    }
    outputs
}

fn outputs_from_kscreen_doctor() -> Vec<MonitorOutput> {
    let Ok(output) = Command::new("kscreen-doctor").arg("-o").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let stdout = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    let mut results = Vec::new();

    let mut name = String::new();
    let mut enabled = false;
    let mut connected = false;
    let mut priority = u32::MAX;
    let mut resolution = String::new();

    let flush = |name: &mut String, enabled: bool, connected: bool, priority: u32, resolution: &mut String, results: &mut Vec<MonitorOutput>| {
        if !name.is_empty() && enabled && connected {
            results.push(make_output(
                name,
                if resolution.is_empty() { "Native" } else { resolution },
                priority == 1 || (priority == u32::MAX && results.is_empty()),
            ));
        }
        name.clear();
        resolution.clear();
    };

    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Output:") {
            flush(&mut name, enabled, connected, priority, &mut resolution, &mut results);
            // "Output: 1 HDMI-A-1 <uuid>"
            name = rest.split_whitespace().nth(1).unwrap_or("").to_string();
            enabled = false;
            connected = false;
            priority = u32::MAX;
        } else if trimmed == "enabled" {
            enabled = true;
        } else if trimmed == "connected" {
            connected = true;
        } else if let Some(rest) = trimmed.strip_prefix("priority ") {
            priority = rest.trim().parse().unwrap_or(u32::MAX);
        } else if let Some(rest) = trimmed.strip_prefix("Geometry:") {
            // "Geometry: 0,0 1920x1080"
            if let Some(res) = rest.split_whitespace().nth(1) {
                resolution = res.to_string();
            }
        }
    }
    flush(&mut name, enabled, connected, priority, &mut resolution, &mut results);

    results
}

fn outputs_from_xrandr() -> Vec<MonitorOutput> {
    let Ok(output) = Command::new("xrandr").arg("--query").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut outputs = Vec::new();
    for line in stdout.lines() {
        let mut tokens = line.split_whitespace();
        let Some(name) = tokens.next() else { continue };
        let rest: Vec<&str> = tokens.collect();
        if !rest.contains(&"connected") {
            continue;
        }
        let is_primary = rest.contains(&"primary");
        let resolution = rest
            .iter()
            .find(|token| {
                token.contains('x')
                    && token.chars().next().map_or(false, |c| c.is_ascii_digit())
            })
            .and_then(|token| token.split('+').next())
            .unwrap_or("Native");
        outputs.push(make_output(name, resolution, is_primary || outputs.is_empty()));
    }
    outputs
}

fn outputs_from_sysfs() -> Vec<MonitorOutput> {
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };
    let mut outputs = Vec::new();
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if let Ok(status) = std::fs::read_to_string(path.join("status")) {
            if status.trim() != "connected" {
                continue;
            }
            let res = std::fs::read_to_string(path.join("modes"))
                .ok()
                .and_then(|modes| {
                    modes
                        .lines()
                        .find(|line| !line.trim().is_empty())
                        .map(|line| line.trim().to_string())
                })
                .unwrap_or_else(|| "1920x1080".to_string());

            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let name = file_name
                .split_once('-')
                .map(|(_, rest)| rest)
                .unwrap_or(file_name)
                .to_string();
            if !name.is_empty() {
                outputs.push(make_output(&name, &res, outputs.is_empty()));
            }
        }
    }
    outputs
}

fn outputs_from_mpvpaper() -> Vec<MonitorOutput> {
    let Ok(output) = Command::new(crate::engine::mpvpaper::resolve_mpvpaper_binary())
        .arg("-d")
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut outputs = Vec::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("[*] Output") {
            let name = rest
                .trim_start_matches(':')
                .split_whitespace()
                .next()
                .unwrap_or("");
            if !name.is_empty() && name != "found" {
                outputs.push(make_output(name, "Native", outputs.is_empty()));
            }
        }
    }
    outputs
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse_resolution(res: &str) -> (u32, u32) {
    if let Some((w, h)) = res.split_once('x') {
        let w_digits: String = w.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
        let h_digits: String = h.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
        let width = w_digits.parse::<u32>().unwrap_or(1920);
        let height = h_digits.parse::<u32>().unwrap_or(1080);
        (
            if width == 0 { 1920 } else { width },
            if height == 0 { 1080 } else { height },
        )
    } else {
        (1920, 1080)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_resolution_standard() {
        assert_eq!(parse_resolution("1920x1080"), (1920, 1080));
        assert_eq!(parse_resolution("2560x1440"), (2560, 1440));
        assert_eq!(parse_resolution("3840x2160"), (3840, 2160));
    }

    #[test]
    fn test_parse_resolution_with_refresh_rate() {
        assert_eq!(parse_resolution("1920x1080@60Hz"), (1920, 1080));
        assert_eq!(parse_resolution("2560x1440@144.00"), (2560, 1440));
        assert_eq!(parse_resolution(" 1920x1080 (current)"), (1920, 1080));
    }

    #[test]
    fn test_parse_resolution_invalid_or_zero() {
        assert_eq!(parse_resolution("invalid"), (1920, 1080));
        assert_eq!(parse_resolution("0x0"), (1920, 1080));
        assert_eq!(parse_resolution(""), (1920, 1080));
    }

    #[test]
    fn test_aspect_ratio() {
        let m = MonitorOutput {
            name: "DP-1".into(),
            description: "DisplayPort 1".into(),
            resolution: "1920x1080".into(),
            width: 1920,
            height: 1080,
            is_primary: true,
        };
        let ratio = m.aspect_ratio();
        assert!((ratio - (16.0 / 9.0)).abs() < 0.01);

        let m_zero = MonitorOutput {
            name: "DP-1".into(),
            description: "DisplayPort 1".into(),
            resolution: "0x0".into(),
            width: 0,
            height: 0,
            is_primary: false,
        };
        assert_eq!(m_zero.aspect_ratio(), 16.0 / 9.0);
    }

    #[test]
    fn test_hotplug_topology_diff() {
        let old_outputs = vec![
            MonitorOutput {
                name: "eDP-1".into(),
                description: "Built-in".into(),
                resolution: "1920x1080".into(),
                width: 1920,
                height: 1080,
                is_primary: true,
            },
        ];

        let docked_outputs = vec![
            MonitorOutput {
                name: "DP-1".into(),
                description: "Dock Screen 1".into(),
                resolution: "2560x1440".into(),
                width: 2560,
                height: 1440,
                is_primary: true,
            },
            MonitorOutput {
                name: "DP-2".into(),
                description: "Dock Screen 2".into(),
                resolution: "1920x1080".into(),
                width: 1920,
                height: 1080,
                is_primary: false,
            },
        ];

        let disconnected: Vec<_> = old_outputs.iter()
            .filter(|old| !docked_outputs.iter().any(|d| d.name == old.name))
            .collect();
        assert_eq!(disconnected.len(), 1);
        assert_eq!(disconnected[0].name, "eDP-1");

        let added: Vec<_> = docked_outputs.iter()
            .filter(|d| !old_outputs.iter().any(|old| old.name == d.name))
            .collect();
        assert_eq!(added.len(), 2);
        assert_eq!(added[0].name, "DP-1");
        assert_eq!(added[1].name, "DP-2");
    }
}
