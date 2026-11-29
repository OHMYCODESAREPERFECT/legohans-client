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

const FOCUS_SCRIPT: &str = r##"Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class LauncherFocus {
    public delegate bool EnumWindowsProc(IntPtr h, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumWindowsProc cb, IntPtr p);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int n);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint f);
    static IntPtr found = IntPtr.Zero;
    public static bool Focus(string title) {
        found = IntPtr.Zero;
        EnumWindows((h, p) => {
            if (!IsWindowVisible(h)) return true;
            var s = new StringBuilder(512);
            GetWindowText(h, s, s.Capacity);
            if (s.ToString() == title) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        if (found == IntPtr.Zero) return false;
        ShowWindow(found, 9);
        SetWindowPos(found, new IntPtr(-1), 0, 0, 0, 0, 3);
        SetForegroundWindow(found);
        SetWindowPos(found, new IntPtr(-2), 0, 0, 0, 0, 3);
        return true;
    }
}
"@
if ([LauncherFocus]::Focus("Legohan's Client")) { exit 0 } else { exit 1 }
"##;

/// Focus an existing launcher window on Windows.
#[cfg(target_os = "windows")]
fn focus_existing_launcher() -> bool {
    let path = env::temp_dir().join(format!("lc-focus-launcher-{}.ps1", std::process::id()));
    if std::fs::write(&path, FOCUS_SCRIPT).is_err() {
        return false;
    }
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            path.to_string_lossy().as_ref(),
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
        std::thread::sleep(std::time::Duration::from_millis(1200));
        let _ = focus_existing_launcher();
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
