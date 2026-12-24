// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan
// Rust port (modified, 2026) of ukengine from ibus-unikey.
// Original ukengine: Copyright (C) 2000-2005 Pham Kim Long, LGPL-2.0-or-later.

//! Vietnamese vowel sequences, consonant sequences, and CV/VC/CVC validation tables.
//! Ported directly from `ibus-unikey/ukengine/ukengine.cpp` (`VSeqList`, `CSeqList`, `VCPairList`).

use crate::lexi::VnSym;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum VowelSeq {
    A = 0,
    Ar,
    Ab,
    E,
    Er,
    I,
    O,
    Or,
    Oh,
    U,
    Uh,
    Y,
    Ai,
    Ao,
    Au,
    Ay,
    Aru,
    Ary,
    Eo,
    Eu,
    Eru,
    Ia,
    Ie,
    Ier,
    Iu,
    Oa,
    Oab,
    Oe,
    Oi,
    Ori,
    Ohi,
    Ua,
    Uar,
    Ue,
    Uer,
    Ui,
    Uo,
    Uor,
    Uoh,
    Uu,
    Uy,
    Uha,
    Uhi,
    Uho,
    Uhoh,
    Uhu,
    Ye,
    Yer,
    Ieu,
    Ieru,
    Oai,
    Oay,
    Oeo,
    Uay,
    Uary,
    Uoi,
    Uou,
    Uori,
    Uohi,
    Uohu,
    Uya,
    Uye,
    Uyer,
    Uyu,
    Uhoi,
    Uhou,
    Uhohi,
    Uhohu,
    Yeu,
    Yeru,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ConSeq {
    B = 0,
    C,
    Ch,
    D,
    Dd,
    Dz,
    G,
    Gh,
    Gi,
    Gin,
    H,
    K,
    Kh,
    L,
    M,
    N,
    Ng,
    Ngh,
    Nh,
    P,
    Ph,
    Q,
    Qu,
    R,
    S,
    T,
    Th,
    Tr,
    V,
    X,
}

#[derive(Debug, Clone, Copy)]
pub struct VowelSeqInfo {
    pub len: usize,
    pub complete: bool,
    pub con_suffix: bool,
    pub v: [Option<VnSym>; 3],
    pub sub: [Option<VowelSeq>; 3],
    pub roof_pos: Option<usize>,
    pub with_roof: Option<VowelSeq>,
    pub hook_pos: Option<usize>,
    pub with_hook: Option<VowelSeq>,
}

#[derive(Debug, Clone, Copy)]
pub struct ConSeqInfo {
    pub len: usize,
    pub c: [Option<VnSym>; 3],
    pub suffix: bool,
}

use ConSeq as CS;
use VnSym as S;
use VowelSeq as VS;

pub const VSEQ_LIST: [VowelSeqInfo; 70] = [
    // 1-vowel sequences
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::A), None, None], sub: [Some(VS::A), None, None], roof_pos: None, with_roof: Some(VS::Ar), hook_pos: None, with_hook: Some(VS::Ab) },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Ar), None, None], sub: [Some(VS::Ar), None, None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: Some(VS::Ab) },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Ab), None, None], sub: [Some(VS::Ab), None, None], roof_pos: None, with_roof: Some(VS::Ar), hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::E), None, None], sub: [Some(VS::E), None, None], roof_pos: None, with_roof: Some(VS::Er), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Er), None, None], sub: [Some(VS::Er), None, None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::I), None, None], sub: [Some(VS::I), None, None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::O), None, None], sub: [Some(VS::O), None, None], roof_pos: None, with_roof: Some(VS::Or), hook_pos: None, with_hook: Some(VS::Oh) },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Or), None, None], sub: [Some(VS::Or), None, None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: Some(VS::Oh) },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Oh), None, None], sub: [Some(VS::Oh), None, None], roof_pos: None, with_roof: Some(VS::Or), hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::U), None, None], sub: [Some(VS::U), None, None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: Some(VS::Uh) },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Uh), None, None], sub: [Some(VS::Uh), None, None], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [Some(S::Y), None, None], sub: [Some(VS::Y), None, None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    // 2-vowel sequences
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::A), Some(S::I), None], sub: [Some(VS::A), Some(VS::Ai), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::A), Some(S::O), None], sub: [Some(VS::A), Some(VS::Ao), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::A), Some(S::U), None], sub: [Some(VS::A), Some(VS::Au), None], roof_pos: None, with_roof: Some(VS::Aru), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::A), Some(S::Y), None], sub: [Some(VS::A), Some(VS::Ay), None], roof_pos: None, with_roof: Some(VS::Ary), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Ar), Some(S::U), None], sub: [Some(VS::Ar), Some(VS::Aru), None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Ar), Some(S::Y), None], sub: [Some(VS::Ar), Some(VS::Ary), None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::E), Some(S::O), None], sub: [Some(VS::E), Some(VS::Eo), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: false, con_suffix: false, v: [Some(S::E), Some(S::U), None], sub: [Some(VS::E), Some(VS::Eu), None], roof_pos: None, with_roof: Some(VS::Eru), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Er), Some(S::U), None], sub: [Some(VS::Er), Some(VS::Eru), None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::I), Some(S::A), None], sub: [Some(VS::I), Some(VS::Ia), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [Some(S::I), Some(S::E), None], sub: [Some(VS::I), Some(VS::Ie), None], roof_pos: None, with_roof: Some(VS::Ier), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::I), Some(S::Er), None], sub: [Some(VS::I), Some(VS::Ier), None], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::I), Some(S::U), None], sub: [Some(VS::I), Some(VS::Iu), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::O), Some(S::A), None], sub: [Some(VS::O), Some(VS::Oa), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: Some(VS::Oab) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::O), Some(S::Ab), None], sub: [Some(VS::O), Some(VS::Oab), None], roof_pos: None, with_roof: None, hook_pos: Some(1), with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::O), Some(S::E), None], sub: [Some(VS::O), Some(VS::Oe), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::O), Some(S::I), None], sub: [Some(VS::O), Some(VS::Oi), None], roof_pos: None, with_roof: Some(VS::Ori), hook_pos: None, with_hook: Some(VS::Ohi) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Or), Some(S::I), None], sub: [Some(VS::Or), Some(VS::Ori), None], roof_pos: Some(0), with_roof: None, hook_pos: None, with_hook: Some(VS::Ohi) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Oh), Some(S::I), None], sub: [Some(VS::Oh), Some(VS::Ohi), None], roof_pos: None, with_roof: Some(VS::Ori), hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::U), Some(S::A), None], sub: [Some(VS::U), Some(VS::Ua), None], roof_pos: None, with_roof: Some(VS::Uar), hook_pos: None, with_hook: Some(VS::Uha) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::U), Some(S::Ar), None], sub: [Some(VS::U), Some(VS::Uar), None], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [Some(S::U), Some(S::E), None], sub: [Some(VS::U), Some(VS::Ue), None], roof_pos: None, with_roof: Some(VS::Uer), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::U), Some(S::Er), None], sub: [Some(VS::U), Some(VS::Uer), None], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::U), Some(S::I), None], sub: [Some(VS::U), Some(VS::Ui), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: Some(VS::Uhi) },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [Some(S::U), Some(S::O), None], sub: [Some(VS::U), Some(VS::Uo), None], roof_pos: None, with_roof: Some(VS::Uor), hook_pos: None, with_hook: Some(VS::Uho) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::U), Some(S::Or), None], sub: [Some(VS::U), Some(VS::Uor), None], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: Some(VS::Uoh) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::U), Some(S::Oh), None], sub: [Some(VS::U), Some(VS::Uoh), None], roof_pos: None, with_roof: Some(VS::Uor), hook_pos: Some(1), with_hook: Some(VS::Uhoh) },
    VowelSeqInfo { len: 2, complete: false, con_suffix: false, v: [Some(S::U), Some(S::U), None], sub: [Some(VS::U), Some(VS::Uu), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: Some(VS::Uhu) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::U), Some(S::Y), None], sub: [Some(VS::U), Some(VS::Uy), None], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Uh), Some(S::A), None], sub: [Some(VS::Uh), Some(VS::Uha), None], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Uh), Some(S::I), None], sub: [Some(VS::Uh), Some(VS::Uhi), None], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [Some(S::Uh), Some(S::O), None], sub: [Some(VS::Uh), Some(VS::Uho), None], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: Some(VS::Uhoh) },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::Uh), Some(S::Oh), None], sub: [Some(VS::Uh), Some(VS::Uhoh), None], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [Some(S::Uh), Some(S::U), None], sub: [Some(VS::Uh), Some(VS::Uhu), None], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [Some(S::Y), Some(S::E), None], sub: [Some(VS::Y), Some(VS::Ye), None], roof_pos: None, with_roof: Some(VS::Yer), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [Some(S::Y), Some(S::Er), None], sub: [Some(VS::Y), Some(VS::Yer), None], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
    // 3-vowel sequences
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::I), Some(S::E), Some(S::U)], sub: [Some(VS::I), Some(VS::Ie), Some(VS::Ieu)], roof_pos: None, with_roof: Some(VS::Ieru), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::I), Some(S::Er), Some(S::U)], sub: [Some(VS::I), Some(VS::Ier), Some(VS::Ieru)], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::O), Some(S::A), Some(S::I)], sub: [Some(VS::O), Some(VS::Oa), Some(VS::Oai)], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::O), Some(S::A), Some(S::Y)], sub: [Some(VS::O), Some(VS::Oa), Some(VS::Oay)], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::O), Some(S::E), Some(S::O)], sub: [Some(VS::O), Some(VS::Oe), Some(VS::Oeo)], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::U), Some(S::A), Some(S::Y)], sub: [Some(VS::U), Some(VS::Ua), Some(VS::Uay)], roof_pos: None, with_roof: Some(VS::Uary), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::U), Some(S::Ar), Some(S::Y)], sub: [Some(VS::U), Some(VS::Uar), Some(VS::Uary)], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::U), Some(S::O), Some(S::I)], sub: [Some(VS::U), Some(VS::Uo), Some(VS::Uoi)], roof_pos: None, with_roof: Some(VS::Uori), hook_pos: None, with_hook: Some(VS::Uhoi) },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::U), Some(S::O), Some(S::U)], sub: [Some(VS::U), Some(VS::Uo), Some(VS::Uou)], roof_pos: None, with_roof: None, hook_pos: None, with_hook: Some(VS::Uhou) },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::U), Some(S::Or), Some(S::I)], sub: [Some(VS::U), Some(VS::Uor), Some(VS::Uori)], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: Some(VS::Uohi) },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::U), Some(S::Oh), Some(S::I)], sub: [Some(VS::U), Some(VS::Uoh), Some(VS::Uohi)], roof_pos: None, with_roof: Some(VS::Uori), hook_pos: Some(1), with_hook: Some(VS::Uhohi) },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::U), Some(S::Oh), Some(S::U)], sub: [Some(VS::U), Some(VS::Uoh), Some(VS::Uohu)], roof_pos: None, with_roof: None, hook_pos: Some(1), with_hook: Some(VS::Uhohu) },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::U), Some(S::Y), Some(S::A)], sub: [Some(VS::U), Some(VS::Uy), Some(VS::Uya)], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: false, con_suffix: true, v: [Some(S::U), Some(S::Y), Some(S::E)], sub: [Some(VS::U), Some(VS::Uy), Some(VS::Uye)], roof_pos: None, with_roof: Some(VS::Uyer), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: true, v: [Some(S::U), Some(S::Y), Some(S::Er)], sub: [Some(VS::U), Some(VS::Uy), Some(VS::Uyer)], roof_pos: Some(2), with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::U), Some(S::Y), Some(S::U)], sub: [Some(VS::U), Some(VS::Uy), Some(VS::Uyu)], roof_pos: None, with_roof: None, hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::Uh), Some(S::O), Some(S::I)], sub: [Some(VS::Uh), Some(VS::Uho), Some(VS::Uhoi)], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: Some(VS::Uhohi) },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::Uh), Some(S::O), Some(S::U)], sub: [Some(VS::Uh), Some(VS::Uho), Some(VS::Uhou)], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: Some(VS::Uhohu) },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::Uh), Some(S::Oh), Some(S::I)], sub: [Some(VS::Uh), Some(VS::Uhoh), Some(VS::Uhohi)], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::Uh), Some(S::Oh), Some(S::U)], sub: [Some(VS::Uh), Some(VS::Uhoh), Some(VS::Uhohu)], roof_pos: None, with_roof: None, hook_pos: Some(0), with_hook: None },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [Some(S::Y), Some(S::E), Some(S::U)], sub: [Some(VS::Y), Some(VS::Ye), Some(VS::Yeu)], roof_pos: None, with_roof: Some(VS::Yeru), hook_pos: None, with_hook: None },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [Some(S::Y), Some(S::Er), Some(S::U)], sub: [Some(VS::Y), Some(VS::Yer), Some(VS::Yeru)], roof_pos: Some(1), with_roof: None, hook_pos: None, with_hook: None },
];

pub const CSEQ_LIST: [ConSeqInfo; 30] = [
    ConSeqInfo { len: 1, c: [Some(S::B), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::C), None, None], suffix: true },
    ConSeqInfo { len: 2, c: [Some(S::C), Some(S::H), None], suffix: true },
    ConSeqInfo { len: 1, c: [Some(S::D), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::Dd), None, None], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::D), Some(S::Z), None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::G), None, None], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::G), Some(S::H), None], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::G), Some(S::I), None], suffix: false },
    ConSeqInfo { len: 3, c: [Some(S::G), Some(S::I), Some(S::N)], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::H), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::K), None, None], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::K), Some(S::H), None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::L), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::M), None, None], suffix: true },
    ConSeqInfo { len: 1, c: [Some(S::N), None, None], suffix: true },
    ConSeqInfo { len: 2, c: [Some(S::N), Some(S::G), None], suffix: true },
    ConSeqInfo { len: 3, c: [Some(S::N), Some(S::G), Some(S::H)], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::N), Some(S::H), None], suffix: true },
    ConSeqInfo { len: 1, c: [Some(S::P), None, None], suffix: true },
    ConSeqInfo { len: 2, c: [Some(S::P), Some(S::H), None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::Q), None, None], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::Q), Some(S::U), None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::R), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::S), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::T), None, None], suffix: true },
    ConSeqInfo { len: 2, c: [Some(S::T), Some(S::H), None], suffix: false },
    ConSeqInfo { len: 2, c: [Some(S::T), Some(S::R), None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::V), None, None], suffix: false },
    ConSeqInfo { len: 1, c: [Some(S::X), None, None], suffix: false },
];

const VC_PAIRS: &[(VowelSeq, ConSeq)] = &[
    (VS::A, CS::C), (VS::A, CS::Ch), (VS::A, CS::M), (VS::A, CS::N), (VS::A, CS::Ng), (VS::A, CS::Nh), (VS::A, CS::P), (VS::A, CS::T),
    (VS::Ar, CS::C), (VS::Ar, CS::M), (VS::Ar, CS::N), (VS::Ar, CS::Ng), (VS::Ar, CS::P), (VS::Ar, CS::T),
    (VS::Ab, CS::C), (VS::Ab, CS::M), (VS::Ab, CS::N), (VS::Ab, CS::Ng), (VS::Ab, CS::P), (VS::Ab, CS::T),
    (VS::E, CS::C), (VS::E, CS::Ch), (VS::E, CS::M), (VS::E, CS::N), (VS::E, CS::Ng), (VS::E, CS::Nh), (VS::E, CS::P), (VS::E, CS::T),
    (VS::Er, CS::C), (VS::Er, CS::Ch), (VS::Er, CS::M), (VS::Er, CS::N), (VS::Er, CS::Nh), (VS::Er, CS::P), (VS::Er, CS::T),
    (VS::I, CS::C), (VS::I, CS::Ch), (VS::I, CS::M), (VS::I, CS::N), (VS::I, CS::Nh), (VS::I, CS::P), (VS::I, CS::T),
    (VS::O, CS::C), (VS::O, CS::M), (VS::O, CS::N), (VS::O, CS::Ng), (VS::O, CS::P), (VS::O, CS::T),
    (VS::Or, CS::C), (VS::Or, CS::M), (VS::Or, CS::N), (VS::Or, CS::Ng), (VS::Or, CS::P), (VS::Or, CS::T),
    (VS::Oh, CS::M), (VS::Oh, CS::N), (VS::Oh, CS::P), (VS::Oh, CS::T),
    (VS::U, CS::C), (VS::U, CS::M), (VS::U, CS::N), (VS::U, CS::Ng), (VS::U, CS::P), (VS::U, CS::T),
    (VS::Uh, CS::C), (VS::Uh, CS::M), (VS::Uh, CS::N), (VS::Uh, CS::Ng), (VS::Uh, CS::T),
    (VS::Y, CS::T),
    (VS::Ie, CS::C), (VS::Ie, CS::M), (VS::Ie, CS::N), (VS::Ie, CS::Ng), (VS::Ie, CS::P), (VS::Ie, CS::T),
    (VS::Ier, CS::C), (VS::Ier, CS::M), (VS::Ier, CS::N), (VS::Ier, CS::Ng), (VS::Ier, CS::P), (VS::Ier, CS::T),
    (VS::Oa, CS::C), (VS::Oa, CS::Ch), (VS::Oa, CS::M), (VS::Oa, CS::N), (VS::Oa, CS::Ng), (VS::Oa, CS::Nh), (VS::Oa, CS::P), (VS::Oa, CS::T),
    (VS::Oab, CS::C), (VS::Oab, CS::M), (VS::Oab, CS::N), (VS::Oab, CS::Ng), (VS::Oab, CS::T),
    (VS::Oe, CS::N), (VS::Oe, CS::T),
    (VS::Ua, CS::N), (VS::Ua, CS::Ng), (VS::Ua, CS::T),
    (VS::Uar, CS::N), (VS::Uar, CS::Ng), (VS::Uar, CS::T),
    (VS::Ue, CS::C), (VS::Ue, CS::Ch), (VS::Ue, CS::N), (VS::Ue, CS::Nh),
    (VS::Uer, CS::C), (VS::Uer, CS::Ch), (VS::Uer, CS::N), (VS::Uer, CS::Nh),
    (VS::Uo, CS::C), (VS::Uo, CS::M), (VS::Uo, CS::N), (VS::Uo, CS::Ng), (VS::Uo, CS::P), (VS::Uo, CS::T),
    (VS::Uor, CS::C), (VS::Uor, CS::M), (VS::Uor, CS::N), (VS::Uor, CS::Ng), (VS::Uor, CS::T),
    (VS::Uho, CS::C), (VS::Uho, CS::M), (VS::Uho, CS::N), (VS::Uho, CS::Ng), (VS::Uho, CS::P), (VS::Uho, CS::T),
    (VS::Uhoh, CS::C), (VS::Uhoh, CS::M), (VS::Uhoh, CS::N), (VS::Uhoh, CS::Ng), (VS::Uhoh, CS::P), (VS::Uhoh, CS::T),
    (VS::Uy, CS::C), (VS::Uy, CS::Ch), (VS::Uy, CS::N), (VS::Uy, CS::Nh), (VS::Uy, CS::P), (VS::Uy, CS::T),
    (VS::Ye, CS::M), (VS::Ye, CS::N), (VS::Ye, CS::Ng), (VS::Ye, CS::P), (VS::Ye, CS::T),
    (VS::Yer, CS::M), (VS::Yer, CS::N), (VS::Yer, CS::Ng), (VS::Yer, CS::T),
    (VS::Uye, CS::N), (VS::Uye, CS::T),
    (VS::Uyer, CS::N), (VS::Uyer, CS::T),
];

const ALL_VSEQ: [VowelSeq; 70] = [
    VS::A, VS::Ar, VS::Ab, VS::E, VS::Er, VS::I, VS::O, VS::Or, VS::Oh, VS::U, VS::Uh, VS::Y,
    VS::Ai, VS::Ao, VS::Au, VS::Ay, VS::Aru, VS::Ary, VS::Eo, VS::Eu, VS::Eru, VS::Ia, VS::Ie,
    VS::Ier, VS::Iu, VS::Oa, VS::Oab, VS::Oe, VS::Oi, VS::Ori, VS::Ohi, VS::Ua, VS::Uar, VS::Ue,
    VS::Uer, VS::Ui, VS::Uo, VS::Uor, VS::Uoh, VS::Uu, VS::Uy, VS::Uha, VS::Uhi, VS::Uho,
    VS::Uhoh, VS::Uhu, VS::Ye, VS::Yer, VS::Ieu, VS::Ieru, VS::Oai, VS::Oay, VS::Oeo, VS::Uay,
    VS::Uary, VS::Uoi, VS::Uou, VS::Uori, VS::Uohi, VS::Uohu, VS::Uya, VS::Uye, VS::Uyer, VS::Uyu,
    VS::Uhoi, VS::Uhou, VS::Uhohi, VS::Uhohu, VS::Yeu, VS::Yeru,
];

const ALL_CSEQ: [ConSeq; 30] = [
    CS::B, CS::C, CS::Ch, CS::D, CS::Dd, CS::Dz, CS::G, CS::Gh, CS::Gi, CS::Gin, CS::H, CS::K,
    CS::Kh, CS::L, CS::M, CS::N, CS::Ng, CS::Ngh, CS::Nh, CS::P, CS::Ph, CS::Q, CS::Qu, CS::R,
    CS::S, CS::T, CS::Th, CS::Tr, CS::V, CS::X,
];

impl VowelSeq {
    #[inline]
    pub fn info(self) -> &'static VowelSeqInfo {
        &VSEQ_LIST[self as usize]
    }
}

impl ConSeq {
    #[inline]
    pub fn info(self) -> &'static ConSeqInfo {
        &CSEQ_LIST[self as usize]
    }
}

pub fn lookup_vseq(v1: Option<VnSym>, v2: Option<VnSym>, v3: Option<VnSym>) -> Option<VowelSeq> {
    let target = [v1, v2, v3];
    for (idx, info) in VSEQ_LIST.iter().enumerate() {
        if info.v == target {
            return Some(ALL_VSEQ[idx]);
        }
    }
    None
}

pub fn lookup_cseq(c1: Option<VnSym>, c2: Option<VnSym>, c3: Option<VnSym>) -> Option<ConSeq> {
    let target = [c1, c2, c3];
    for (idx, info) in CSEQ_LIST.iter().enumerate() {
        if info.c == target {
            return Some(ALL_CSEQ[idx]);
        }
    }
    None
}

pub fn is_valid_cv(c: Option<ConSeq>, v: Option<VowelSeq>) -> bool {
    let (Some(c), Some(v)) = (c, v) else {
        return true;
    };
    let v_info = v.info();
    if (c == CS::Gi && v_info.v[0] == Some(S::I)) || (c == CS::Qu && v_info.v[0] == Some(S::U)) {
        return false;
    }
    if c == CS::K {
        return matches!(
            v,
            VS::E
                | VS::I
                | VS::Y
                | VS::Er
                | VS::Eo
                | VS::Eu
                | VS::Eru
                | VS::Ia
                | VS::Ie
                | VS::Ier
                | VS::Ieu
                | VS::Ieru
        );
    }
    true
}

pub fn is_valid_vc(v: Option<VowelSeq>, c: Option<ConSeq>) -> bool {
    let (Some(v), Some(c)) = (v, c) else {
        return true;
    };
    if !v.info().con_suffix || !c.info().suffix {
        return false;
    }
    VC_PAIRS.contains(&(v, c))
}

pub fn is_valid_cvc(c1: Option<ConSeq>, v: Option<VowelSeq>, c2: Option<ConSeq>) -> bool {
    let Some(v) = v else {
        return c1.is_none() || c2.is_some();
    };
    let Some(c1) = c1 else {
        return is_valid_vc(Some(v), c2);
    };
    let Some(c2) = c2 else {
        return is_valid_cv(Some(c1), Some(v));
    };

    let ok_cv = is_valid_cv(Some(c1), Some(v));
    let ok_vc = is_valid_vc(Some(v), Some(c2));
    if ok_cv && ok_vc {
        return true;
    }
    if !ok_vc {
        // Exceptions from ukengine.cpp: quyn, quynh, gieng, giêng
        if c1 == CS::Qu && v == VS::Y && matches!(c2, CS::N | CS::Nh) {
            return true;
        }
        if c1 == CS::Gi && matches!(v, VS::E | VS::Er) && matches!(c2, CS::N | CS::Ng) {
            return true;
        }
    }
    false
}
