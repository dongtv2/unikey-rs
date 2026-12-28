// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Settings and engine state shared by the key tap and the menu bar.

use crate::handler::Handler;
use unikey_platform::config::{AppConfig, InputMethodArg};

pub struct State {
    pub cfg: AppConfig,
    pub handler: Handler,
}

impl State {
    pub fn new(cfg: AppConfig) -> Self {
        let handler = Handler::new(&cfg);
        Self { cfg, handler }
    }

    pub fn toggle(&mut self) -> bool {
        self.handler.toggle_enabled()
    }

    pub fn set_input_method(&mut self, method: InputMethodArg) {
        self.cfg.input_method = method;
        self.handler.set_options(self.cfg.engine_options());
        if let Err(e) = self.cfg.save_input_method() {
            eprintln!("[unikey-macos] Choice not saved: {e:#}");
        }
    }

    pub fn set_modern_tone(&mut self, modern: bool) {
        self.cfg.modern_tone = modern;
        self.handler.set_options(self.cfg.engine_options());
        if let Err(e) = self.cfg.save_modern_tone() {
            eprintln!("[unikey-macos] Choice not saved: {e:#}");
        }
    }

    /// Short text for the menu bar.
    pub fn title(&self) -> &'static str {
        if self.handler.is_enabled() {
            "VN"
        } else {
            "EN"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_follows_toggle() {
        let mut s = State::new(AppConfig::default());
        assert_eq!(s.title(), "VN");
        assert!(!s.toggle());
        assert_eq!(s.title(), "EN");
    }
}
