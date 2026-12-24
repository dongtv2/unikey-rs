// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! US-QWERTY Linux `evdev::KeyCode` <-> ASCII character mapping & modifier state tracker.

use evdev::KeyCode;

#[derive(Debug, Default, Clone, Copy)]
pub struct ModifierState {
    pub left_shift: bool,
    pub right_shift: bool,
    pub left_ctrl: bool,
    pub right_ctrl: bool,
    pub left_alt: bool,
    pub right_alt: bool,
    pub left_meta: bool,
    pub right_meta: bool,
    pub caps_lock: bool,
}

impl ModifierState {
    pub fn shift(&self) -> bool {
        self.left_shift || self.right_shift
    }

    pub fn ctrl(&self) -> bool {
        self.left_ctrl || self.right_ctrl
    }

    pub fn alt(&self) -> bool {
        self.left_alt || self.right_alt
    }

    pub fn meta(&self) -> bool {
        self.left_meta || self.right_meta
    }

    /// True if any non-Shift command modifier is active (Ctrl, Alt, or Super/Meta).
    pub fn has_command_modifier(&self) -> bool {
        self.ctrl() || self.alt() || self.meta()
    }

    /// Update modifier state from an evdev key event (`value`: 0=release, 1=press, 2=repeat).
    /// Returns true if the key was a modifier key.
    pub fn update(&mut self, key: KeyCode, value: i32) -> bool {
        let pressed = value != 0;
        match key {
            KeyCode::KEY_LEFTSHIFT => self.left_shift = pressed,
            KeyCode::KEY_RIGHTSHIFT => self.right_shift = pressed,
            KeyCode::KEY_LEFTCTRL => self.left_ctrl = pressed,
            KeyCode::KEY_RIGHTCTRL => self.right_ctrl = pressed,
            KeyCode::KEY_LEFTALT => self.left_alt = pressed,
            KeyCode::KEY_RIGHTALT => self.right_alt = pressed,
            KeyCode::KEY_LEFTMETA => self.left_meta = pressed,
            KeyCode::KEY_RIGHTMETA => self.right_meta = pressed,
            KeyCode::KEY_CAPSLOCK => {
                if value == 1 {
                    self.caps_lock = !self.caps_lock;
                }
            }
            _ => return false,
        }
        true
    }
}

pub fn is_word_reset_key(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::KEY_ENTER
            | KeyCode::KEY_KPENTER
            | KeyCode::KEY_TAB
            | KeyCode::KEY_ESC
            | KeyCode::KEY_LEFT
            | KeyCode::KEY_RIGHT
            | KeyCode::KEY_UP
            | KeyCode::KEY_DOWN
            | KeyCode::KEY_HOME
            | KeyCode::KEY_END
            | KeyCode::KEY_PAGEUP
            | KeyCode::KEY_PAGEDOWN
            | KeyCode::KEY_DELETE
    )
}

/// Convert a physical US QWERTY keycode + Shift/CapsLock into a printable ASCII char.
pub fn keycode_to_ascii(key: KeyCode, shift: bool, caps_lock: bool) -> Option<char> {
    let alpha_upper = shift ^ caps_lock;
    let letter = match key {
        KeyCode::KEY_A => Some('a'),
        KeyCode::KEY_B => Some('b'),
        KeyCode::KEY_C => Some('c'),
        KeyCode::KEY_D => Some('d'),
        KeyCode::KEY_E => Some('e'),
        KeyCode::KEY_F => Some('f'),
        KeyCode::KEY_G => Some('g'),
        KeyCode::KEY_H => Some('h'),
        KeyCode::KEY_I => Some('i'),
        KeyCode::KEY_J => Some('j'),
        KeyCode::KEY_K => Some('k'),
        KeyCode::KEY_L => Some('l'),
        KeyCode::KEY_M => Some('m'),
        KeyCode::KEY_N => Some('n'),
        KeyCode::KEY_O => Some('o'),
        KeyCode::KEY_P => Some('p'),
        KeyCode::KEY_Q => Some('q'),
        KeyCode::KEY_R => Some('r'),
        KeyCode::KEY_S => Some('s'),
        KeyCode::KEY_T => Some('t'),
        KeyCode::KEY_U => Some('u'),
        KeyCode::KEY_V => Some('v'),
        KeyCode::KEY_W => Some('w'),
        KeyCode::KEY_X => Some('x'),
        KeyCode::KEY_Y => Some('y'),
        KeyCode::KEY_Z => Some('z'),
        _ => None,
    };
    if let Some(ch) = letter {
        return Some(if alpha_upper {
            ch.to_ascii_uppercase()
        } else {
            ch
        });
    }

    let pair = match key {
        KeyCode::KEY_1 => ('1', '!'),
        KeyCode::KEY_2 => ('2', '@'),
        KeyCode::KEY_3 => ('3', '#'),
        KeyCode::KEY_4 => ('4', '$'),
        KeyCode::KEY_5 => ('5', '%'),
        KeyCode::KEY_6 => ('6', '^'),
        KeyCode::KEY_7 => ('7', '&'),
        KeyCode::KEY_8 => ('8', '*'),
        KeyCode::KEY_9 => ('9', '('),
        KeyCode::KEY_0 => ('0', ')'),
        KeyCode::KEY_MINUS => ('-', '_'),
        KeyCode::KEY_EQUAL => ('=', '+'),
        KeyCode::KEY_LEFTBRACE => ('[', '{'),
        KeyCode::KEY_RIGHTBRACE => (']', '}'),
        KeyCode::KEY_BACKSLASH => ('\\', '|'),
        KeyCode::KEY_SEMICOLON => (';', ':'),
        KeyCode::KEY_APOSTROPHE => ('\'', '"'),
        KeyCode::KEY_GRAVE => ('`', '~'),
        KeyCode::KEY_COMMA => (',', '<'),
        KeyCode::KEY_DOT => ('.', '>'),
        KeyCode::KEY_SLASH => ('/', '?'),
        KeyCode::KEY_SPACE => (' ', ' '),
        _ => return None,
    };
    Some(if shift { pair.1 } else { pair.0 })
}

/// Convert a printable ASCII character back into `(KeyCode, needs_shift)` for uinput emission.
pub fn ascii_to_keycode(ch: char) -> Option<(KeyCode, bool)> {
    if ch.is_ascii_alphabetic() {
        let shift = ch.is_ascii_uppercase();
        let code = match ch.to_ascii_lowercase() {
            'a' => KeyCode::KEY_A,
            'b' => KeyCode::KEY_B,
            'c' => KeyCode::KEY_C,
            'd' => KeyCode::KEY_D,
            'e' => KeyCode::KEY_E,
            'f' => KeyCode::KEY_F,
            'g' => KeyCode::KEY_G,
            'h' => KeyCode::KEY_H,
            'i' => KeyCode::KEY_I,
            'j' => KeyCode::KEY_J,
            'k' => KeyCode::KEY_K,
            'l' => KeyCode::KEY_L,
            'm' => KeyCode::KEY_M,
            'n' => KeyCode::KEY_N,
            'o' => KeyCode::KEY_O,
            'p' => KeyCode::KEY_P,
            'q' => KeyCode::KEY_Q,
            'r' => KeyCode::KEY_R,
            's' => KeyCode::KEY_S,
            't' => KeyCode::KEY_T,
            'u' => KeyCode::KEY_U,
            'v' => KeyCode::KEY_V,
            'w' => KeyCode::KEY_W,
            'x' => KeyCode::KEY_X,
            'y' => KeyCode::KEY_Y,
            'z' => KeyCode::KEY_Z,
            _ => return None,
        };
        return Some((code, shift));
    }

    let mapped = match ch {
        ' ' => (KeyCode::KEY_SPACE, false),
        '1' => (KeyCode::KEY_1, false),
        '!' => (KeyCode::KEY_1, true),
        '2' => (KeyCode::KEY_2, false),
        '@' => (KeyCode::KEY_2, true),
        '3' => (KeyCode::KEY_3, false),
        '#' => (KeyCode::KEY_3, true),
        '4' => (KeyCode::KEY_4, false),
        '$' => (KeyCode::KEY_4, true),
        '5' => (KeyCode::KEY_5, false),
        '%' => (KeyCode::KEY_5, true),
        '6' => (KeyCode::KEY_6, false),
        '^' => (KeyCode::KEY_6, true),
        '7' => (KeyCode::KEY_7, false),
        '&' => (KeyCode::KEY_7, true),
        '8' => (KeyCode::KEY_8, false),
        '*' => (KeyCode::KEY_8, true),
        '9' => (KeyCode::KEY_9, false),
        '(' => (KeyCode::KEY_9, true),
        '0' => (KeyCode::KEY_0, false),
        ')' => (KeyCode::KEY_0, true),
        '-' => (KeyCode::KEY_MINUS, false),
        '_' => (KeyCode::KEY_MINUS, true),
        '=' => (KeyCode::KEY_EQUAL, false),
        '+' => (KeyCode::KEY_EQUAL, true),
        '[' => (KeyCode::KEY_LEFTBRACE, false),
        '{' => (KeyCode::KEY_LEFTBRACE, true),
        ']' => (KeyCode::KEY_RIGHTBRACE, false),
        '}' => (KeyCode::KEY_RIGHTBRACE, true),
        '\\' => (KeyCode::KEY_BACKSLASH, false),
        '|' => (KeyCode::KEY_BACKSLASH, true),
        ';' => (KeyCode::KEY_SEMICOLON, false),
        ':' => (KeyCode::KEY_SEMICOLON, true),
        '\'' => (KeyCode::KEY_APOSTROPHE, false),
        '"' => (KeyCode::KEY_APOSTROPHE, true),
        '`' => (KeyCode::KEY_GRAVE, false),
        '~' => (KeyCode::KEY_GRAVE, true),
        ',' => (KeyCode::KEY_COMMA, false),
        '<' => (KeyCode::KEY_COMMA, true),
        '.' => (KeyCode::KEY_DOT, false),
        '>' => (KeyCode::KEY_DOT, true),
        '/' => (KeyCode::KEY_SLASH, false),
        '?' => (KeyCode::KEY_SLASH, true),
        _ => return None,
    };
    Some(mapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_roundtrip() {
        for ch in 'a'..='z' {
            let (kc, shift) = ascii_to_keycode(ch).unwrap();
            assert!(!shift);
            assert_eq!(keycode_to_ascii(kc, false, false), Some(ch));
            assert_eq!(
                keycode_to_ascii(kc, true, false),
                Some(ch.to_ascii_uppercase())
            );
            assert_eq!(
                keycode_to_ascii(kc, false, true),
                Some(ch.to_ascii_uppercase())
            );
            assert_eq!(keycode_to_ascii(kc, true, true), Some(ch));
        }
    }
}
