// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan
// Rust port (modified, 2026) of ukengine from ibus-unikey.
// Original ukengine: Copyright (C) 2000-2005 Pham Kim Long, LGPL-2.0-or-later.

//! Input method key mappings (Telex, SimpleTelex, SimpleTelex2, VNI) and character classification.
//! Ported from `ibus-unikey/ukengine/inputproc.cpp`.

use crate::lexi::VnSym;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMethod {
    Telex,
    SimpleTelex,
    SimpleTelex2,
    Vni,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharType {
    Vn,
    WordBreak,
    NonVn,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    RoofAll,
    RoofA,
    RoofE,
    RoofO,
    HookAll,
    HookUo,
    Bowl,
    Dd,
    Tone(u8), // 0..=5
    TelexW,
    MapChar { sym: VnSym, caps: bool },
    Normal,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    pub action: KeyAction,
    pub ch_type: CharType,
    pub vn_sym: Option<VnSym>,
    pub caps: bool,
    pub ch: char,
}

const WORD_BREAK_SYMS: &[char] = &[
    ',', ';', ':', '.', '"', '\'', '!', '?', ' ', '<', '>', '=', '+', '-', '*', '/', '\\', '_',
    '@', '#', '$', '%', '&', '(', ')', '{', '}', '[', ']', '|',
];

pub fn classify_char(ch: char) -> CharType {
    if (ch as u32) <= 32 {
        return if ch == ' ' {
            CharType::WordBreak
        } else {
            CharType::Reset
        };
    }
    if WORD_BREAK_SYMS.contains(&ch) {
        return CharType::WordBreak;
    }
    if ch.is_ascii_alphabetic() {
        return match ch.to_ascii_lowercase() {
            'f' | 'j' | 'w' => CharType::NonVn,
            _ => CharType::Vn,
        };
    }
    CharType::NonVn
}

pub fn map_key(method: InputMethod, ch: char) -> KeyEvent {
    let ch_type = classify_char(ch);
    let (vn_sym, caps) = match VnSym::from_ascii(ch) {
        Some((s, c)) => (Some(s), c),
        None => (None, false),
    };

    let upper = ch.to_ascii_uppercase();
    let action = match method {
        InputMethod::Telex => match ch {
            '[' => KeyAction::MapChar { sym: VnSym::Oh, caps: false },
            ']' => KeyAction::MapChar { sym: VnSym::Uh, caps: false },
            '{' => KeyAction::MapChar { sym: VnSym::Oh, caps: true },
            '}' => KeyAction::MapChar { sym: VnSym::Uh, caps: true },
            _ => match upper {
                'Z' => KeyAction::Tone(0),
                'S' => KeyAction::Tone(1),
                'F' => KeyAction::Tone(2),
                'R' => KeyAction::Tone(3),
                'X' => KeyAction::Tone(4),
                'J' => KeyAction::Tone(5),
                'W' => KeyAction::TelexW,
                'A' => KeyAction::RoofA,
                'E' => KeyAction::RoofE,
                'O' => KeyAction::RoofO,
                'D' => KeyAction::Dd,
                _ => KeyAction::Normal,
            },
        },
        InputMethod::SimpleTelex => match upper {
            'Z' => KeyAction::Tone(0),
            'S' => KeyAction::Tone(1),
            'F' => KeyAction::Tone(2),
            'R' => KeyAction::Tone(3),
            'X' => KeyAction::Tone(4),
            'J' => KeyAction::Tone(5),
            'W' => KeyAction::HookAll,
            'A' => KeyAction::RoofA,
            'E' => KeyAction::RoofE,
            'O' => KeyAction::RoofO,
            'D' => KeyAction::Dd,
            _ => KeyAction::Normal,
        },
        InputMethod::SimpleTelex2 => match upper {
            'Z' => KeyAction::Tone(0),
            'S' => KeyAction::Tone(1),
            'F' => KeyAction::Tone(2),
            'R' => KeyAction::Tone(3),
            'X' => KeyAction::Tone(4),
            'J' => KeyAction::Tone(5),
            'W' => KeyAction::TelexW,
            'A' => KeyAction::RoofA,
            'E' => KeyAction::RoofE,
            'O' => KeyAction::RoofO,
            'D' => KeyAction::Dd,
            _ => KeyAction::Normal,
        },
        InputMethod::Vni => match ch {
            '0' => KeyAction::Tone(0),
            '1' => KeyAction::Tone(1),
            '2' => KeyAction::Tone(2),
            '3' => KeyAction::Tone(3),
            '4' => KeyAction::Tone(4),
            '5' => KeyAction::Tone(5),
            '6' => KeyAction::RoofAll,
            '7' => KeyAction::HookUo,
            '8' => KeyAction::Bowl,
            '9' => KeyAction::Dd,
            _ => KeyAction::Normal,
        },
    };

    KeyEvent {
        action,
        ch_type,
        vn_sym,
        caps,
        ch,
    }
}

/// Convert raw key without IM action mapping (used during `restore_key_strokes`).
pub fn raw_symbol_event(ch: char) -> KeyEvent {
    let ch_type = classify_char(ch);
    let (vn_sym, caps) = match VnSym::from_ascii(ch) {
        Some((s, c)) => (Some(s), c),
        None => (None, false),
    };
    KeyEvent {
        action: KeyAction::Normal,
        ch_type,
        vn_sym,
        caps,
        ch,
    }
}
