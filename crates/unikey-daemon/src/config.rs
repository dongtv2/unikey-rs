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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum OutputMode {
    /// Real keystrokes on the `unikeyvn` XKB layout. Works in terminals and GUI apps.
    Xkb,
    /// Native GTK/GNOME Wayland Unicode input (Ctrl+Shift+U + hex + Space). Zero clipboard touch.
    Hex,
    /// Wayland clipboard (wl-copy) + Ctrl+Shift+V — ideal for Warp and Linux terminals.
    Warp,
    /// Wayland clipboard (wl-copy) + Ctrl+V — fallback for non-GTK GUI apps.
    Clipboard,
}

impl OutputMode {
    pub fn next(self) -> Self {
        match self {
            Self::Xkb => Self::Hex,
            Self::Hex => Self::Warp,
            Self::Warp => Self::Clipboard,
            Self::Clipboard => Self::Xkb,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Xkb => "XKB layout unikeyvn",
            Self::Hex => "GNOME/GTK Hex (Ctrl+Shift+U)",
            Self::Warp => "Warp/Terminal (wl-copy + Ctrl+Shift+V)",
            Self::Clipboard => "Clipboard (wl-copy + Ctrl+V)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub input_method: InputMethodArg,
    pub output_mode: OutputMode,
    pub modern_tone: bool,
    pub free_marking: bool,
    pub spell_check: bool,
    pub auto_restore_non_vn: bool,
    pub start_enabled: bool,
    pub notify_on_toggle: bool,
    pub key_delay_us: u64,
    pub clipboard_delay_ms: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            input_method: InputMethodArg::Telex,
            output_mode: OutputMode::Xkb,
            modern_tone: false,
            free_marking: true,
            spell_check: true,
            auto_restore_non_vn: true,
            start_enabled: true,
            notify_on_toggle: true,
            key_delay_us: 1500,
            clipboard_delay_ms: 20,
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
