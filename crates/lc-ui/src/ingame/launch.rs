//! Quit handling for the visual game client.
//!
//! Quit Game closes the game-client process and returns to the Legohan's Client launcher. When a
//! launcher window from the current session is already open, it is focused instead of spawning a
//! duplicate.

use std::{
    env,
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Executable names that can host the launcher.
const HOST_NAMES: [&str; 4] = [
    "legohans-client.exe",
    "legohans-client",
    "lc-app.exe",
    "lc-app",
];

fn find_host_in(dir: &Path) -> Option<PathBuf> {
    HOST_NAMES
        .iter()
        .map(|name| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Locate the launcher executable next to the current game-client executable.
pub fn launcher_path() -> Option<PathBuf> {
    let current = env::current_exe().ok()?;
    let dir = current.parent()?;
    if let Some(host) = find_host_in(dir) {
        return Some(host);
    }
    let is_host = current
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| HOST_NAMES.contains(&name));
    is_host.then_some(current)
}

/// Focus an existing launcher window on Windows.
#[cfg(target_os = "windows")]
fn focus_existing_launcher() -> bool {
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.Interaction]::AppActivate(\"Legohan's Client\")",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
fn focus_existing_launcher() -> bool {
    false
}

/// Focus or start the launcher, then terminate the game client.
pub fn quit_to_launcher() -> ! {
    if !focus_existing_launcher()
        && let Some(path) = launcher_path()
    {
        let _ = Command::new(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_names_include_both_binaries() {
        assert!(HOST_NAMES.contains(&"legohans-client.exe"));
        assert!(HOST_NAMES.contains(&"lc-app.exe"));
    }
}
