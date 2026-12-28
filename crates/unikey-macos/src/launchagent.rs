// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Start-at-login through a per-user LaunchAgent.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub const LABEL: &str = "com.dongthan.unikey-rs";

pub fn plist_path(home: &Path) -> PathBuf {
    home.join("Library")
        .join("LaunchAgents")
        .join(format!("{LABEL}.plist"))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn plist(exe: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>LimitLoadToSessionType</key>
    <string>Aqua</string>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        xml_escape(&exe.to_string_lossy())
    )
}

fn home() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .context("HOME is not set")
}

pub fn is_installed() -> bool {
    home().is_ok_and(|h| plist_path(&h).exists())
}

/// Write the plist for the running executable. It takes effect at the next login;
/// loading it now would start a second copy.
pub fn install() -> Result<PathBuf> {
    let path = plist_path(&home()?);
    let exe = std::env::current_exe().context("Cannot find the running executable")?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, plist(&exe)).with_context(|| format!("Cannot write {}", path.display()))?;
    Ok(path)
}

pub fn uninstall() -> Result<()> {
    let path = plist_path(&home()?);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("Cannot remove {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_runs_the_executable_at_login() {
        let xml = plist(Path::new(
            "/Applications/Unikey-RS.app/Contents/MacOS/unikey-macos",
        ));
        assert!(xml
            .contains("<string>/Applications/Unikey-RS.app/Contents/MacOS/unikey-macos</string>"));
        assert!(xml.contains("<key>RunAtLoad</key>\n    <true/>"));
        assert!(xml.contains(LABEL));
    }

    #[test]
    fn plist_escapes_paths() {
        assert!(plist(Path::new("/a&b/<x>")).contains("/a&amp;b/&lt;x&gt;"));
    }

    #[test]
    fn plist_lives_in_launch_agents() {
        assert_eq!(
            plist_path(Path::new("/Users/me")),
            Path::new("/Users/me/Library/LaunchAgents/com.dongthan.unikey-rs.plist")
        );
    }
}
