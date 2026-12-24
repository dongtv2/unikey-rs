// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan
// Rust port (modified, 2026) of ukengine from ibus-unikey.
// Original ukengine: Copyright (C) 2000-2005 Pham Kim Long, LGPL-2.0-or-later.

//! Vietnamese lexical symbols (`VnLexi`) and Unicode NFC character mapping.
//! Ported from `ibus-unikey/ukengine/vnlexi.h` and `charset.cpp`.

/// Canonical lowercase Vietnamese letter/vowel symbol (without tone or uppercase).
/// Uppercase and tone (`0..=5`) are stored separately in the engine buffer,
/// matching `UkEngine::WordInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum VnSym {
    A,
    Ar, // â
    Ab, // ă
    B,
    C,
    D,
    Dd, // đ
    E,
    Er, // ê
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    Or, // ô
    Oh, // ơ
    P,
    Q,
    R,
    S,
    T,
    U,
    Uh, // ư
    V,
    W,
    X,
    Y,
    Z,
}

impl VnSym {
    pub fn from_ascii(ch: char) -> Option<(Self, bool)> {
        let caps = ch.is_ascii_uppercase();
        let sym = match ch.to_ascii_lowercase() {
            'a' => Self::A,
            'b' => Self::B,
            'c' => Self::C,
            'd' => Self::D,
            'e' => Self::E,
            'f' => Self::F,
            'g' => Self::G,
            'h' => Self::H,
            'i' => Self::I,
            'j' => Self::J,
            'k' => Self::K,
            'l' => Self::L,
            'm' => Self::M,
            'n' => Self::N,
            'o' => Self::O,
            'p' => Self::P,
            'q' => Self::Q,
            'r' => Self::R,
            's' => Self::S,
            't' => Self::T,
            'u' => Self::U,
            'v' => Self::V,
            'w' => Self::W,
            'x' => Self::X,
            'y' => Self::Y,
            'z' => Self::Z,
            _ => return None,
        };
        Some((sym, caps))
    }

    pub fn is_vowel(self) -> bool {
        matches!(
            self,
            Self::A
                | Self::Ar
                | Self::Ab
                | Self::E
                | Self::Er
                | Self::I
                | Self::O
                | Self::Or
                | Self::Oh
                | Self::U
                | Self::Uh
                | Self::Y
        )
    }

    /// True if this symbol carries a Vietnamese diacritic modifier (â, ă, đ, ê, ô, ơ, ư).
    pub fn has_diacritic(self) -> bool {
        matches!(
            self,
            Self::Ar | Self::Ab | Self::Dd | Self::Er | Self::Or | Self::Oh | Self::Uh
        )
    }

    /// Convert canonical symbol + uppercase flag + tone (`0..=5`) into Unicode NFC `char`.
    /// Tone index matches `ukengine`: 0=none, 1=sắc, 2=huyền, 3=hỏi, 4=ngã, 5=nặng.
    pub fn to_unicode(self, caps: bool, tone: u8) -> char {
        let t = (tone as usize).min(5);
        let ch = match (self, caps) {
            (Self::A, false) => ['a', 'á', 'à', 'ả', 'ã', 'ạ'][t],
            (Self::A, true) => ['A', 'Á', 'À', 'Ả', 'Ã', 'Ạ'][t],
            (Self::Ar, false) => ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'][t],
            (Self::Ar, true) => ['Â', 'Ấ', 'Ầ', 'Ẩ', 'Ẫ', 'Ậ'][t],
            (Self::Ab, false) => ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'][t],
            (Self::Ab, true) => ['Ă', 'Ắ', 'Ằ', 'Ẳ', 'Ẵ', 'Ặ'][t],

            (Self::E, false) => ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'][t],
            (Self::E, true) => ['E', 'É', 'È', 'Ẻ', 'Ẽ', 'Ẹ'][t],
            (Self::Er, false) => ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'][t],
            (Self::Er, true) => ['Ê', 'Ế', 'Ề', 'Ể', 'Ễ', 'Ệ'][t],

            (Self::I, false) => ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'][t],
            (Self::I, true) => ['I', 'Í', 'Ì', 'Ỉ', 'Ĩ', 'Ị'][t],

            (Self::O, false) => ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'][t],
            (Self::O, true) => ['O', 'Ó', 'Ò', 'Ỏ', 'Õ', 'Ọ'][t],
            (Self::Or, false) => ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'][t],
            (Self::Or, true) => ['Ô', 'Ố', 'Ồ', 'Ổ', 'Ỗ', 'Ộ'][t],
            (Self::Oh, false) => ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'][t],
            (Self::Oh, true) => ['Ơ', 'Ớ', 'Ờ', 'Ở', 'Ỡ', 'Ợ'][t],

            (Self::U, false) => ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'][t],
            (Self::U, true) => ['U', 'Ú', 'Ù', 'Ủ', 'Ũ', 'Ụ'][t],
            (Self::Uh, false) => ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'][t],
            (Self::Uh, true) => ['Ư', 'Ứ', 'Ừ', 'Ử', 'Ữ', 'Ự'][t],

            (Self::Y, false) => ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'][t],
            (Self::Y, true) => ['Y', 'Ý', 'Ỳ', 'Ỷ', 'Ỹ', 'Ỵ'][t],

            (Self::Dd, false) => 'đ',
            (Self::Dd, true) => 'Đ',

            (Self::B, false) => 'b',
            (Self::B, true) => 'B',
            (Self::C, false) => 'c',
            (Self::C, true) => 'C',
            (Self::D, false) => 'd',
            (Self::D, true) => 'D',
            (Self::F, false) => 'f',
            (Self::F, true) => 'F',
            (Self::G, false) => 'g',
            (Self::G, true) => 'G',
            (Self::H, false) => 'h',
            (Self::H, true) => 'H',
            (Self::J, false) => 'j',
            (Self::J, true) => 'J',
            (Self::K, false) => 'k',
            (Self::K, true) => 'K',
            (Self::L, false) => 'l',
            (Self::L, true) => 'L',
            (Self::M, false) => 'm',
            (Self::M, true) => 'M',
            (Self::N, false) => 'n',
            (Self::N, true) => 'N',
            (Self::P, false) => 'p',
            (Self::P, true) => 'P',
            (Self::Q, false) => 'q',
            (Self::Q, true) => 'Q',
            (Self::R, false) => 'r',
            (Self::R, true) => 'R',
            (Self::S, false) => 's',
            (Self::S, true) => 'S',
            (Self::T, false) => 't',
            (Self::T, true) => 'T',
            (Self::V, false) => 'v',
            (Self::V, true) => 'V',
            (Self::W, false) => 'w',
            (Self::W, true) => 'W',
            (Self::X, false) => 'x',
            (Self::X, true) => 'X',
            (Self::Z, false) => 'z',
            (Self::Z, true) => 'Z',
        };
        ch
    }
}
