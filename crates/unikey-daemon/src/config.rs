// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

use anyhow::{Context, Result};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use unikey_core::{InputMethod, Options};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum InputMethodArg {
    Telex,
    SimpleTelex,
    SimpleTelex2,
    Vni,
}

impl From<InputMethodArg> for InputMethod {
    fn from(value: InputMethodArg) -> Self {
        match value {
            InputMethodArg::Telex => InputMethod::Telex,
            InputMethodArg::SimpleTelex => InputMethod::SimpleTelex,
            InputMethodArg::SimpleTelex2 => InputMethod::SimpleTelex2,
            InputMethodArg::Vni => InputMethod::Vni,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub input_method: InputMethodArg,
    pub modern_tone: bool,
    pub free_marking: bool,
    pub spell_check: bool,
    pub auto_restore_non_vn: bool,
    pub start_enabled: bool,
    pub notify_on_toggle: bool,
    /// Work around inline suggestions in address and search bars.
    pub fix_autocomplete: bool,
    pub key_delay_us: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            input_method: InputMethodArg::Telex,
            modern_tone: false,
            free_marking: true,
            spell_check: true,
            auto_restore_non_vn: true,
            start_enabled: true,
            notify_on_toggle: true,
            fix_autocomplete: true,
            key_delay_us: 1500,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|dir| dir.join("unikey-rs").join("config.toml"))
    }

    pub fn load_or_default() -> Result<Self> {
        let Some(path) = Self::config_path() else {
            return Ok(Self::default());
        };
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file {}", path.display()))?;
        let cfg: Self = toml::from_str(&content)
            .with_context(|| format!("Failed to parse TOML in {}", path.display()))?;
        Ok(cfg)
    }

    /// Persist one setting, leaving the rest of the file (and its comments) untouched.
    fn save_setting(key: &str, value: &str) -> Result<()> {
        let path = Self::config_path().context("No home directory")?;
        let old = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e).context("Failed to read config file"),
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&path, with_setting(&old, key, value))
            .with_context(|| format!("Failed to write config file {}", path.display()))
    }

    pub fn save_input_method(&self) -> Result<()> {
        let value = self
            .input_method
            .to_possible_value()
            .context("Unnamed input method")?;
        Self::save_setting("input_method", &format!("\"{}\"", value.get_name()))
    }

    pub fn save_modern_tone(&self) -> Result<()> {
        Self::save_setting("modern_tone", &self.modern_tone.to_string())
    }

    pub fn engine_options(&self) -> Options {
        Options {
            input_method: self.input_method.into(),
            free_marking: self.free_marking,
            modern_tone: self.modern_tone,
            spell_check: self.spell_check,
            auto_restore_non_vn: self.auto_restore_non_vn,
        }
    }
}

/// `content` (a flat TOML file) with the `key` line replaced, or appended.
fn with_setting(content: &str, key: &str, value: &str) -> String {
    let setting = format!("{key} = {value}");
    let mut found = false;
    let mut out = String::new();
    for line in content.lines() {
        let is_setting = line
            .trim_start()
            .strip_prefix(key)
            .is_some_and(|rest| rest.trim_start().starts_with('='));
        found |= is_setting;
        out.push_str(if is_setting { &setting } else { line });
        out.push('\n');
    }
    if !found {
        out.push_str(&setting);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_a_setting_keeps_the_rest_of_the_file() {
        let old = "# input_method: telex, vni\ninput_method = \"telex\"\nmodern_tone = false\n";
        let new = with_setting(old, "modern_tone", "true");
        assert_eq!(
            new,
            "# input_method: telex, vni\ninput_method = \"telex\"\nmodern_tone = true\n"
        );
        assert!(toml::from_str::<AppConfig>(&new).unwrap().modern_tone);
    }

    #[test]
    fn saving_a_setting_creates_it() {
        let new = with_setting("", "input_method", "\"vni\"");
        let cfg: AppConfig = toml::from_str(&new).unwrap();
        assert_eq!(cfg.input_method, InputMethodArg::Vni);
    }

    #[test]
    fn settings_removed_in_0_1_1_are_ignored() {
        let old = "output_mode = \"hex\"\nclipboard_delay_ms = 20\n";
        assert!(toml::from_str::<AppConfig>(old).is_ok());
    }
}
