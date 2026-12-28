// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Decides what to do with each key press. Pure logic with no macOS calls, so it is
//! unit-tested on any host; `tap.rs` feeds it real events.

use unikey_core::Engine;
use unikey_platform::config::AppConfig;

/// macOS virtual key codes (`kVK_*`) that matter here.
pub mod vk {
    pub const ANSI_Z: u16 = 0x06;
    pub const RETURN: u16 = 0x24;
    pub const TAB: u16 = 0x30;
    pub const DELETE: u16 = 0x33; // Backspace
    pub const ESCAPE: u16 = 0x35;
    pub const KEYPAD_ENTER: u16 = 0x4C;
    pub const FORWARD_DELETE: u16 = 0x75;
    pub const HOME: u16 = 0x73;
    pub const END: u16 = 0x77;
    pub const PAGE_UP: u16 = 0x74;
    pub const PAGE_DOWN: u16 = 0x79;
    pub const LEFT: u16 = 0x7B;
    pub const RIGHT: u16 = 0x7C;
    pub const DOWN: u16 = 0x7D;
    pub const UP: u16 = 0x7E;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct KeyEvent {
    pub keycode: u16,
    pub down: bool,
    pub autorepeat: bool,
    pub shift: bool,
    pub caps_lock: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub cmd: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Let the original event through untouched.
    Pass,
    /// Drop the original event and do nothing else.
    Swallow,
    /// Drop the original event, erase `backspaces` characters, then type `text`.
    Replace { backspaces: usize, text: String },
    /// Drop the original event and flip Vietnamese on/off.
    Toggle,
}

pub struct Handler {
    engine: Engine,
}

impl Handler {
    pub fn new(cfg: &AppConfig) -> Self {
        let mut engine = Engine::new(cfg.engine_options());
        engine.set_enabled(cfg.start_enabled);
        Self { engine }
    }

    pub fn is_enabled(&self) -> bool {
        self.engine.is_enabled()
    }

    pub fn set_options(&mut self, options: unikey_core::Options) {
        self.engine.set_options(options);
        self.engine.reset();
    }

    pub fn toggle_enabled(&mut self) -> bool {
        self.engine.reset();
        self.engine.toggle_enabled()
    }

    /// A click or a lost tap may have moved the caret: never backspace into other text.
    pub fn reset(&mut self) {
        self.engine.reset();
    }

    pub fn handle(&mut self, ev: KeyEvent) -> Action {
        // Ctrl+Option+Z toggles. Swallow the release too, or apps see a stray key-up.
        if ev.keycode == vk::ANSI_Z && ev.ctrl && ev.alt && !ev.cmd && !ev.shift {
            return if ev.down {
                Action::Toggle
            } else {
                Action::Swallow
            };
        }

        if !ev.down {
            return Action::Pass;
        }

        // Shortcuts (Cmd+V, Ctrl+A, ...) and Option combos end the word.
        if ev.ctrl || ev.alt || ev.cmd {
            self.engine.reset();
            return Action::Pass;
        }

        // The system repeats the key itself, so the engine cannot know how many
        // characters appeared: end the word instead of guessing.
        if ev.autorepeat {
            self.engine.reset();
            return Action::Pass;
        }

        if is_word_reset_key(ev.keycode) {
            self.engine.reset();
            return Action::Pass;
        }

        if ev.keycode == vk::DELETE {
            let res = self.engine.process_backspace();
            return if res.consumed {
                Action::Replace {
                    backspaces: res.backspaces,
                    text: res.text,
                }
            } else {
                Action::Pass
            };
        }

        if self.engine.is_enabled() {
            match keycode_to_ascii(ev.keycode, ev.shift, ev.caps_lock) {
                Some(ch) => {
                    let res = self.engine.process_char(ch);
                    if res.consumed {
                        return Action::Replace {
                            backspaces: res.backspaces,
                            text: res.text,
                        };
                    }
                }
                // Keypad digits, function keys and the like change the text (or the
                // caret) without the engine seeing them: end the word.
                None => self.engine.reset(),
            }
        }
        Action::Pass
    }
}

fn is_word_reset_key(keycode: u16) -> bool {
    matches!(
        keycode,
        vk::RETURN
            | vk::KEYPAD_ENTER
            | vk::TAB
            | vk::ESCAPE
            | vk::LEFT
            | vk::RIGHT
            | vk::UP
            | vk::DOWN
            | vk::HOME
            | vk::END
            | vk::PAGE_UP
            | vk::PAGE_DOWN
            | vk::FORWARD_DELETE
    )
}

/// US-QWERTY virtual key code + Shift/CapsLock to the ASCII character it types.
pub fn keycode_to_ascii(keycode: u16, shift: bool, caps_lock: bool) -> Option<char> {
    let letter = match keycode {
        0x00 => 'a',
        0x0B => 'b',
        0x08 => 'c',
        0x02 => 'd',
        0x0E => 'e',
        0x03 => 'f',
        0x05 => 'g',
        0x04 => 'h',
        0x22 => 'i',
        0x26 => 'j',
        0x28 => 'k',
        0x25 => 'l',
        0x2E => 'm',
        0x2D => 'n',
        0x1F => 'o',
        0x23 => 'p',
        0x0C => 'q',
        0x0F => 'r',
        0x01 => 's',
        0x11 => 't',
        0x20 => 'u',
        0x09 => 'v',
        0x0D => 'w',
        0x07 => 'x',
        0x10 => 'y',
        0x06 => 'z',
        _ => {
            let (plain, shifted) = match keycode {
                0x12 => ('1', '!'),
                0x13 => ('2', '@'),
                0x14 => ('3', '#'),
                0x15 => ('4', '$'),
                0x17 => ('5', '%'),
                0x16 => ('6', '^'),
                0x1A => ('7', '&'),
                0x1C => ('8', '*'),
                0x19 => ('9', '('),
                0x1D => ('0', ')'),
                0x1B => ('-', '_'),
                0x18 => ('=', '+'),
                0x21 => ('[', '{'),
                0x1E => (']', '}'),
                0x2A => ('\\', '|'),
                0x29 => (';', ':'),
                0x27 => ('\'', '"'),
                0x32 => ('`', '~'),
                0x2B => (',', '<'),
                0x2F => ('.', '>'),
                0x2C => ('/', '?'),
                0x31 => (' ', ' '),
                _ => return None,
            };
            return Some(if shift { shifted } else { plain });
        }
    };
    Some(if shift ^ caps_lock {
        letter.to_ascii_uppercase()
    } else {
        letter
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(keycode: u16) -> KeyEvent {
        KeyEvent {
            keycode,
            down: true,
            ..Default::default()
        }
    }

    /// Type `text` through the handler and apply replacements to a model text field.
    fn type_text(h: &mut Handler, text: &str) -> String {
        let mut out = String::new();
        for ch in text.chars() {
            let code = (0u16..128)
                .find(|&c| keycode_to_ascii(c, false, false) == Some(ch))
                .unwrap_or_else(|| panic!("no key for {ch:?}"));
            match h.handle(key(code)) {
                Action::Replace { backspaces, text } => {
                    for _ in 0..backspaces {
                        out.pop();
                    }
                    out.push_str(&text);
                }
                _ => out.push(ch),
            }
        }
        out
    }

    #[test]
    fn telex_words() {
        let mut h = Handler::new(&AppConfig::default());
        assert_eq!(
            type_text(&mut h, "vieetj nam tieengs vieetj dduwowngf "),
            "việt nam tiếng việt đường "
        );
    }

    #[test]
    fn vni_words() {
        let cfg = AppConfig {
            input_method: unikey_platform::config::InputMethodArg::Vni,
            ..AppConfig::default()
        };
        let mut h = Handler::new(&cfg);
        assert_eq!(type_text(&mut h, "tie6ng1 vie6t5 "), "tiếng việt ");
    }

    #[test]
    fn shift_and_caps_make_capitals() {
        assert_eq!(keycode_to_ascii(0x00, true, false), Some('A'));
        assert_eq!(keycode_to_ascii(0x00, false, true), Some('A'));
        assert_eq!(keycode_to_ascii(0x00, true, true), Some('a'));
        assert_eq!(keycode_to_ascii(0x12, true, false), Some('!'));
    }

    #[test]
    fn toggle_hotkey_swallows_press_and_release() {
        let mut h = Handler::new(&AppConfig::default());
        let hot = KeyEvent {
            keycode: vk::ANSI_Z,
            down: true,
            ctrl: true,
            alt: true,
            ..Default::default()
        };
        assert_eq!(h.handle(hot), Action::Toggle);
        assert_eq!(h.handle(KeyEvent { down: false, ..hot }), Action::Swallow);
    }

    #[test]
    fn disabled_engine_passes_keys_through() {
        let mut h = Handler::new(&AppConfig {
            start_enabled: false,
            ..AppConfig::default()
        });
        assert_eq!(type_text(&mut h, "vieetj"), "vieetj");
    }

    #[test]
    fn command_shortcuts_pass_and_end_the_word() {
        let mut h = Handler::new(&AppConfig::default());
        assert_eq!(type_text(&mut h, "a"), "a");
        let cmd_a = KeyEvent {
            cmd: true,
            ..key(0x00)
        };
        assert_eq!(h.handle(cmd_a), Action::Pass);
        // The earlier "a" is no longer part of the word, so "s" is just "s".
        assert_eq!(h.handle(key(0x01)), Action::Pass);
    }

    #[test]
    fn autorepeat_and_navigation_reset_the_word() {
        let mut h = Handler::new(&AppConfig::default());
        type_text(&mut h, "a");
        assert_eq!(h.handle(key(vk::LEFT)), Action::Pass);
        assert_eq!(h.handle(key(0x01)), Action::Pass);
        type_text(&mut h, "a");
        let repeat = KeyEvent {
            autorepeat: true,
            ..key(0x00)
        };
        assert_eq!(h.handle(repeat), Action::Pass);
        assert_eq!(h.handle(key(0x01)), Action::Pass);
    }

    #[test]
    fn unmapped_keys_end_the_word() {
        // Keypad 1 (kVK_ANSI_Keypad1 = 0x53) types a character the engine never sees; the
        // word must end or the next Backspace would erase the wrong amount.
        let mut h = Handler::new(&AppConfig::default());
        type_text(&mut h, "a");
        assert_eq!(h.handle(key(0x53)), Action::Pass);
        assert_eq!(h.handle(key(0x01)), Action::Pass); // "s" is no longer a tone mark
    }

    #[test]
    fn backspace_without_a_word_passes_through() {
        let mut h = Handler::new(&AppConfig::default());
        assert_eq!(h.handle(key(vk::DELETE)), Action::Pass);
    }
}
