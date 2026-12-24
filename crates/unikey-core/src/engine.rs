// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan
// Rust port (modified, 2026) of ukengine from ibus-unikey.
// Original ukengine: Copyright (C) 2000-2005 Pham Kim Long, LGPL-2.0-or-later.

//! Core Vietnamese input state machine ported from `ibus-unikey/ukengine/ukengine.cpp`.

use crate::input::{classify_char, map_key, raw_symbol_event, CharType, InputMethod, KeyAction, KeyEvent};
use crate::lexi::VnSym;
use crate::tables::{is_valid_cv, is_valid_cvc, lookup_cseq, lookup_vseq, ConSeq, VowelSeq};

const MAX_BUFFER: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub input_method: InputMethod,
    pub free_marking: bool,
    pub modern_tone: bool,
    pub spell_check: bool,
    pub auto_restore_non_vn: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input_method: InputMethod::Telex,
            free_marking: true,
            modern_tone: false,
            spell_check: true,
            auto_restore_non_vn: true,
        }
    }
}

/// Output produced by processing a single keystroke or backspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessResult {
    /// True if the engine handled/modified the text; false if the raw key should pass through.
    pub consumed: bool,
    /// Number of characters to erase via Backspace before emitting `text`.
    pub backspaces: usize,
    /// UTF-8 Unicode NFC text to emit after the backspaces.
    pub text: String,
}

impl ProcessResult {
    fn pass_through() -> Self {
        Self {
            consumed: false,
            backspaces: 0,
            text: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordForm {
    NonVn,
    Empty,
    C,
    V,
    Cv,
    Vc,
    Cvc,
}

#[derive(Debug, Clone, Copy)]
struct WordEntry {
    form: WordForm,
    c1_offset: Option<usize>,
    v_offset: Option<usize>,
    c2_offset: Option<usize>,
    vseq: Option<VowelSeq>,
    cseq: Option<ConSeq>,
    caps: bool,
    tone: u8,
    vn_sym: Option<VnSym>,
    raw_char: char,
}

#[derive(Debug, Clone, Copy)]
struct KeyStrokeEntry {
    ch: char,
    ch_type: CharType,
    converted: bool,
}

pub struct Engine {
    options: Options,
    enabled: bool,
    buffer: Vec<WordEntry>,
    key_strokes: Vec<KeyStrokeEntry>,
    single_mode: bool,
    used_as_map_char: bool,

    // Per-call transient state
    change_pos: usize,
    backs: usize,
    reverted: bool,
    key_restored: bool,
    key_restoring: bool,
    override_output: Option<String>,
}

impl Engine {
    pub fn new(options: Options) -> Self {
        Self {
            options,
            enabled: true,
            buffer: Vec::with_capacity(MAX_BUFFER),
            key_strokes: Vec::with_capacity(MAX_BUFFER),
            single_mode: false,
            used_as_map_char: false,
            change_pos: 0,
            backs: 0,
            reverted: false,
            key_restored: false,
            key_restoring: false,
            override_output: None,
        }
    }

    pub fn options(&self) -> Options {
        self.options
    }

    pub fn set_options(&mut self, options: Options) {
        self.options = options;
        self.reset();
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.reset();
        }
    }

    pub fn toggle_enabled(&mut self) -> bool {
        let next = !self.enabled;
        self.set_enabled(next);
        next
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.key_strokes.clear();
        self.single_mode = false;
        self.used_as_map_char = false;
    }

    /// Process a printable ASCII character (with Shift/CapsLock already resolved into `ch`).
    pub fn process_char(&mut self, ch: char) -> ProcessResult {
        if !self.enabled {
            return ProcessResult::pass_through();
        }

        self.prepare_buffer();
        self.backs = 0;
        self.change_pos = self.buffer.len();
        self.reverted = false;
        self.key_restored = false;
        self.key_restoring = false;
        self.override_output = None;

        let ev = map_key(self.options.input_method, ch);
        let mut modified = match ev.action {
            KeyAction::RoofAll | KeyAction::RoofA | KeyAction::RoofE | KeyAction::RoofO => {
                self.process_roof(ev)
            }
            KeyAction::HookAll | KeyAction::HookUo | KeyAction::Bowl => self.process_hook(ev),
            KeyAction::Dd => self.process_dd(ev),
            KeyAction::Tone(tone) => self.process_tone(ev, tone),
            KeyAction::TelexW => self.process_telex_w(ev),
            KeyAction::MapChar { sym, caps } => self.process_map_char(ev, sym, caps),
            KeyAction::Normal => self.process_append(ev),
        };

        if let Some(last) = self.buffer.last() {
            if last.form == WordForm::NonVn
                && ev.ch_type == CharType::Vn
                && (!self.options.spell_check || self.single_mode)
            {
                modified = self.process_no_spell_check(ev);
            }
        }

        if !self.buffer.is_empty() {
            self.key_strokes.push(KeyStrokeEntry {
                ch: ev.ch,
                ch_type: classify_char(ev.ch),
                converted: modified && !self.key_restored,
            });
        }

        if !modified {
            return ProcessResult::pass_through();
        }

        let text = match self.override_output.take() {
            Some(s) => s,
            None => self.render_from(self.change_pos),
        };

        ProcessResult {
            consumed: true,
            backspaces: self.backs,
            text,
        }
    }

    /// Process a Backspace keystroke, repositioning the tone mark if deleting a vowel/consonant
    /// shifts the tone position (matching `UkEngine::processBackspace`).
    pub fn process_backspace(&mut self) -> ProcessResult {
        if !self.enabled || self.buffer.is_empty() {
            return ProcessResult::pass_through();
        }

        let cur = self.buffer.len() - 1;
        self.backs = 0;
        self.change_pos = self.buffer.len();
        self.mark_change(cur);

        let simple_pop = cur == 0
            || matches!(
                self.buffer[cur].form,
                WordForm::Empty | WordForm::NonVn | WordForm::C
            )
            || matches!(
                self.buffer[cur - 1].form,
                WordForm::C | WordForm::Cvc | WordForm::Vc
            );

        if simple_pop {
            self.buffer.pop();
            self.sync_key_stroke_buffer();
            return ProcessResult::pass_through();
        }

        let Some(v_off) = self.buffer[cur].v_offset else {
            self.buffer.pop();
            self.sync_key_stroke_buffer();
            return ProcessResult::pass_through();
        };

        let v_end = cur - v_off;
        let Some(vs) = self.buffer[v_end].vseq else {
            self.buffer.pop();
            self.sync_key_stroke_buffer();
            return ProcessResult::pass_through();
        };
        let Some(new_vs) = self.buffer[cur - 1].vseq else {
            self.buffer.pop();
            self.sync_key_stroke_buffer();
            return ProcessResult::pass_through();
        };

        let v_start = v_end + 1 - vs.info().len;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == cur);
        let new_tone_pos = v_start + self.get_tone_position(new_vs, true);
        let tone = self.buffer[cur_tone_pos].tone;

        if tone == 0 || cur_tone_pos == new_tone_pos || (cur_tone_pos == cur && self.buffer[cur].tone != 0) {
            self.buffer.pop();
            self.sync_key_stroke_buffer();
            return ProcessResult::pass_through();
        }

        self.mark_change(new_tone_pos);
        self.buffer[new_tone_pos].tone = tone;
        self.mark_change(cur_tone_pos);
        self.buffer[cur_tone_pos].tone = 0;
        self.buffer.pop();
        self.sync_key_stroke_buffer();

        let text = self.render_from(self.change_pos);
        ProcessResult {
            consumed: true,
            backspaces: self.backs,
            text,
        }
    }

    /// Convenience helper for testing/CLI: simulate typing an entire sequence of ASCII characters
    /// (supports `\x08` as Backspace) and return the final rendered string.
    pub fn type_sequence(&mut self, input: &str) -> String {
        let mut out = String::new();
        for ch in input.chars() {
            if ch == '\x08' {
                let res = self.process_backspace();
                if res.consumed {
                    pop_chars(&mut out, res.backspaces);
                    out.push_str(&res.text);
                } else {
                    out.pop();
                }
            } else {
                let res = self.process_char(ch);
                if res.consumed {
                    pop_chars(&mut out, res.backspaces);
                    out.push_str(&res.text);
                } else {
                    out.push(ch);
                }
            }
        }
        out
    }

    fn mark_change(&mut self, pos: usize) {
        if pos < self.change_pos {
            self.backs += self.change_pos - pos;
            self.change_pos = pos;
        }
    }

    fn render_from(&self, start: usize) -> String {
        let mut s = String::new();
        for entry in &self.buffer[start..] {
            if let Some(sym) = entry.vn_sym {
                s.push(sym.to_unicode(entry.caps, entry.tone));
            } else {
                s.push(entry.raw_char);
            }
        }
        s
    }

    fn prepare_buffer(&mut self) {
        if self.buffer.len() + 10 >= MAX_BUFFER {
            let half = self.buffer.len() / 2;
            if let Some(rel) = self.buffer[half..].iter().position(|e| e.form == WordForm::Empty) {
                self.buffer.drain(0..=half + rel);
            } else {
                self.buffer.clear();
            }
        }
        if self.key_strokes.len() + 2 >= MAX_BUFFER {
            let half = self.key_strokes.len() / 2;
            self.key_strokes.drain(0..half);
        }
    }

    fn sync_key_stroke_buffer(&mut self) {
        self.key_strokes.pop();
        if let Some(last) = self.buffer.last() {
            if last.form == WordForm::Empty {
                while let Some(k) = self.key_strokes.last() {
                    if k.ch_type == CharType::WordBreak {
                        break;
                    }
                    self.key_strokes.pop();
                }
            }
        }
    }

    fn get_tone_position(&self, vs: VowelSeq, terminated: bool) -> usize {
        let info = vs.info();
        if info.len == 1 {
            return 0;
        }
        if let Some(rp) = info.roof_pos {
            return rp;
        }
        if let Some(hp) = info.hook_pos {
            if matches!(vs, VowelSeq::Uhoh | VowelSeq::Uhohi | VowelSeq::Uhohu) {
                return 1;
            }
            return hp;
        }
        if info.len == 3 {
            return 1;
        }
        if self.options.modern_tone && matches!(vs, VowelSeq::Oa | VowelSeq::Oe | VowelSeq::Uy) {
            return 1;
        }
        if terminated { 0 } else { 1 }
    }

    fn process_roof(&mut self, ev: KeyEvent) -> bool {
        if self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let cur = self.buffer.len() - 1;
        let Some(v_off) = self.buffer[cur].v_offset else {
            return self.process_append(ev);
        };

        let target = match ev.action {
            KeyAction::RoofA => Some(VnSym::Ar),
            KeyAction::RoofE => Some(VnSym::Er),
            KeyAction::RoofO => Some(VnSym::Or),
            _ => None,
        };

        let v_end = cur - v_off;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let v_start = v_end + 1 - vs.info().len;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == cur);
        let tone = self.buffer[cur_tone_pos].tone;

        let mut double_change_uo = false;
        let new_vs_opt = if matches!(
            vs,
            VowelSeq::Uho | VowelSeq::Uhoh | VowelSeq::Uhoi | VowelSeq::Uhohi
        ) {
            double_change_uo = true;
            lookup_vseq(Some(VnSym::U), Some(VnSym::Or), vs.info().v[2])
        } else {
            vs.info().with_roof
        };

        let new_vs: VowelSeq;
        let mut roof_removed = false;

        if let Some(cand_vs) = new_vs_opt {
            let p_info = cand_vs.info();
            let rp = p_info.roof_pos.unwrap_or(0);
            if let Some(t) = target {
                if p_info.v[rp] != Some(t) {
                    return self.process_append(ev);
                }
            }

            let c1 = self.buffer[cur].c1_offset.and_then(|o| self.buffer[cur - o].cseq);
            let c2 = self.buffer[cur].c2_offset.and_then(|o| self.buffer[cur - o].cseq);
            if !is_valid_cvc(c1, Some(cand_vs), c2) {
                return self.process_append(ev);
            }

            let change_pos = if double_change_uo { v_start } else { v_start + rp };
            if !self.options.free_marking && change_pos != cur {
                return self.process_append(ev);
            }

            self.mark_change(change_pos);
            if double_change_uo {
                self.buffer[v_start].vn_sym = Some(VnSym::U);
                self.buffer[v_start + 1].vn_sym = Some(VnSym::Or);
            } else {
                self.buffer[change_pos].vn_sym = p_info.v[rp];
            }
            new_vs = cand_vs;
        } else {
            let Some(rp) = vs.info().roof_pos else {
                return self.process_append(ev);
            };
            let cur_ch = self.buffer[v_start + rp].vn_sym;
            if let Some(t) = target {
                if cur_ch != Some(t) {
                    return self.process_append(ev);
                }
            }
            let change_pos = v_start + rp;
            if !self.options.free_marking && change_pos != cur {
                return self.process_append(ev);
            }
            let new_ch = match cur_ch {
                Some(VnSym::Ar) => VnSym::A,
                Some(VnSym::Er) => VnSym::E,
                _ => VnSym::O,
            };
            self.mark_change(change_pos);
            self.buffer[change_pos].vn_sym = Some(new_ch);

            let len = vs.info().len;
            new_vs = match len {
                3 => lookup_vseq(
                    self.buffer[v_start].vn_sym,
                    self.buffer[v_start + 1].vn_sym,
                    self.buffer[v_start + 2].vn_sym,
                ),
                2 => lookup_vseq(self.buffer[v_start].vn_sym, self.buffer[v_start + 1].vn_sym, None),
                _ => lookup_vseq(self.buffer[v_start].vn_sym, None, None),
            }
            .unwrap_or(vs);
            roof_removed = true;
        }

        let p_info = new_vs.info();
        for i in 0..p_info.len {
            self.buffer[v_start + i].vseq = p_info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == cur);
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos].tone = 0;
        }

        if roof_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }
        true
    }

    fn process_hook_with_uo(&mut self, ev: KeyEvent) -> bool {
        let cur = self.buffer.len() - 1;
        let Some(v_off) = self.buffer[cur].v_offset else {
            return self.process_append(ev);
        };
        if !self.options.free_marking && v_off != 0 {
            return self.process_append(ev);
        }

        let v_end = cur - v_off;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let v_start = v_end + 1 - vs.info().len;
        let v = vs.info().v;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == cur);
        let tone = self.buffer[cur_tone_pos].tone;

        let mut hook_removed = false;
        let new_vs: VowelSeq;

        if v[0] == Some(VnSym::U) {
            if matches!(v[1], Some(VnSym::O) | Some(VnSym::Or)) {
                // Special Unikey rule: "thuo" + w -> "thuơ" (thuở)
                let is_th_prefix = matches!(vs, VowelSeq::Uo | VowelSeq::Uor)
                    && v_end == cur
                    && self.buffer[cur].form == WordForm::Cv
                    && cur >= 2
                    && self.buffer[cur - 2].cseq == Some(ConSeq::Th);
                if is_th_prefix {
                    new_vs = VowelSeq::Uoh;
                    self.mark_change(v_start + 1);
                    self.buffer[v_start + 1].vn_sym = Some(VnSym::Oh);
                } else {
                    let mid = vs.info().with_hook.unwrap_or(vs);
                    self.mark_change(v_start);
                    self.buffer[v_start].vn_sym = Some(VnSym::Uh);
                    new_vs = mid.info().with_hook.unwrap_or(mid);
                    self.buffer[v_start + 1].vn_sym = Some(VnSym::Oh);
                }
            } else {
                // uo+ -> u+o+
                new_vs = vs.info().with_hook.unwrap_or(vs);
                self.mark_change(v_start);
                self.buffer[v_start].vn_sym = Some(VnSym::Uh);
            }
        } else {
            // v[0] == Uh
            if v[1] == Some(VnSym::O) {
                new_vs = vs.info().with_hook.unwrap_or(vs);
                self.mark_change(v_start + 1);
                self.buffer[v_start + 1].vn_sym = Some(VnSym::Oh);
            } else {
                // u+o+ -> uo (undo)
                new_vs = lookup_vseq(Some(VnSym::U), Some(VnSym::O), v[2]).unwrap_or(VowelSeq::Uo);
                self.mark_change(v_start);
                self.buffer[v_start].vn_sym = Some(VnSym::U);
                self.buffer[v_start + 1].vn_sym = Some(VnSym::O);
                hook_removed = true;
            }
        }

        let p_info = new_vs.info();
        for i in 0..p_info.len {
            self.buffer[v_start + i].vseq = p_info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == cur);
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos].tone = 0;
        }

        if hook_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }
        true
    }

    fn process_hook(&mut self, ev: KeyEvent) -> bool {
        if self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let cur = self.buffer.len() - 1;
        let Some(v_off) = self.buffer[cur].v_offset else {
            return self.process_append(ev);
        };

        let v_end = cur - v_off;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let v = vs.info().v;

        if vs.info().len > 1
            && ev.action != KeyAction::Bowl
            && matches!(v[0], Some(VnSym::U) | Some(VnSym::Uh))
            && matches!(v[1], Some(VnSym::O) | Some(VnSym::Oh) | Some(VnSym::Or))
        {
            return self.process_hook_with_uo(ev);
        }

        let v_start = v_end + 1 - vs.info().len;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == cur);
        let tone = self.buffer[cur_tone_pos].tone;

        let new_vs: VowelSeq;
        let mut hook_removed = false;

        if let Some(cand_vs) = vs.info().with_hook {
            let p_info = cand_vs.info();
            let hp = p_info.hook_pos.unwrap_or(0);
            let target_sym = p_info.v[hp];
            match ev.action {
                KeyAction::Bowl if target_sym != Some(VnSym::Ab) => return self.process_append(ev),
                KeyAction::HookUo if target_sym == Some(VnSym::Ab) => return self.process_append(ev),
                _ => {}
            }

            let c1 = self.buffer[cur].c1_offset.and_then(|o| self.buffer[cur - o].cseq);
            let c2 = self.buffer[cur].c2_offset.and_then(|o| self.buffer[cur - o].cseq);
            if !is_valid_cvc(c1, Some(cand_vs), c2) {
                return self.process_append(ev);
            }

            let change_pos = v_start + hp;
            if !self.options.free_marking && change_pos != cur {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            self.buffer[change_pos].vn_sym = target_sym;
            new_vs = cand_vs;
        } else {
            let Some(hp) = vs.info().hook_pos else {
                return self.process_append(ev);
            };
            let cur_ch = self.buffer[v_start + hp].vn_sym;
            let change_pos = v_start + hp;
            if !self.options.free_marking && change_pos != cur {
                return self.process_append(ev);
            }
            match ev.action {
                KeyAction::Bowl if cur_ch != Some(VnSym::Ab) => return self.process_append(ev),
                KeyAction::HookUo if cur_ch == Some(VnSym::Ab) => return self.process_append(ev),
                _ => {}
            }
            let new_ch = match cur_ch {
                Some(VnSym::Ab) => VnSym::A,
                Some(VnSym::Uh) => VnSym::U,
                _ => VnSym::O,
            };
            self.mark_change(change_pos);
            self.buffer[change_pos].vn_sym = Some(new_ch);

            let len = vs.info().len;
            new_vs = match len {
                3 => lookup_vseq(
                    self.buffer[v_start].vn_sym,
                    self.buffer[v_start + 1].vn_sym,
                    self.buffer[v_start + 2].vn_sym,
                ),
                2 => lookup_vseq(self.buffer[v_start].vn_sym, self.buffer[v_start + 1].vn_sym, None),
                _ => lookup_vseq(self.buffer[v_start].vn_sym, None, None),
            }
            .unwrap_or(vs);
            hook_removed = true;
        }

        let p_info = new_vs.info();
        for i in 0..p_info.len {
            self.buffer[v_start + i].vseq = p_info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == cur);
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos].tone = 0;
        }

        if hook_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }
        true
    }

    fn process_tone(&mut self, ev: KeyEvent, tone: u8) -> bool {
        if self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let cur = self.buffer.len() - 1;

        // Special handling for "gi" and "gin" (e.g., "gì", "gìn")
        if self.buffer[cur].form == WordForm::C
            && matches!(self.buffer[cur].cseq, Some(ConSeq::Gi) | Some(ConSeq::Gin))
        {
            let p = if self.buffer[cur].cseq == Some(ConSeq::Gi) {
                cur
            } else {
                cur - 1
            };
            if self.buffer[p].tone == 0 && tone == 0 {
                return self.process_append(ev);
            }
            self.mark_change(p);
            if self.buffer[p].tone == tone {
                self.buffer[p].tone = 0;
                self.single_mode = false;
                self.process_append(ev);
                self.reverted = true;
                return true;
            }
            self.buffer[p].tone = tone;
            return true;
        }

        let Some(v_off) = self.buffer[cur].v_offset else {
            return self.process_append(ev);
        };
        let v_end = cur - v_off;
        let Some(vs) = self.buffer[v_end].vseq else {
            return self.process_append(ev);
        };
        let info = vs.info();

        if self.options.spell_check && !self.options.free_marking && !info.complete {
            return self.process_append(ev);
        }

        if matches!(self.buffer[cur].form, WordForm::Vc | WordForm::Cvc) {
            if matches!(
                self.buffer[cur].cseq,
                Some(ConSeq::C | ConSeq::Ch | ConSeq::P | ConSeq::T)
            ) && matches!(tone, 2 | 3 | 4)
            {
                return self.process_append(ev);
            }
        }

        let tone_offset = self.get_tone_position(vs, v_end == cur);
        let tone_pos = v_end + 1 - info.len + tone_offset;

        if self.buffer[tone_pos].tone == 0 && tone == 0 {
            return self.process_append(ev);
        }

        if self.buffer[tone_pos].tone == tone {
            self.mark_change(tone_pos);
            self.buffer[tone_pos].tone = 0;
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
            return true;
        }

        self.mark_change(tone_pos);
        self.buffer[tone_pos].tone = tone;
        true
    }

    fn process_dd(&mut self, ev: KeyEvent) -> bool {
        if self.buffer.is_empty() {
            return self.process_append(ev);
        }
        let cur = self.buffer.len() - 1;

        // Allow dd even inside non-Vn sequences if preceding char is not a vowel (abbreviations)
        if self.buffer[cur].form == WordForm::NonVn && self.buffer[cur].vn_sym == Some(VnSym::D) {
            let prev_is_vowel = cur > 0
                && self.buffer[cur - 1]
                    .vn_sym
                    .map(VnSym::is_vowel)
                    .unwrap_or(false);
            if !prev_is_vowel {
                self.single_mode = true;
                self.mark_change(cur);
                self.buffer[cur].cseq = Some(ConSeq::Dd);
                self.buffer[cur].vn_sym = Some(VnSym::Dd);
                self.buffer[cur].form = WordForm::C;
                self.buffer[cur].c1_offset = Some(0);
                self.buffer[cur].c2_offset = None;
                self.buffer[cur].v_offset = None;
                return true;
            }
        }

        let Some(c1_off) = self.buffer[cur].c1_offset else {
            return self.process_append(ev);
        };
        let pos = cur - c1_off;
        if !self.options.free_marking && pos != cur {
            return self.process_append(ev);
        }

        if self.buffer[pos].cseq == Some(ConSeq::D) {
            self.mark_change(pos);
            self.buffer[pos].cseq = Some(ConSeq::Dd);
            self.buffer[pos].vn_sym = Some(VnSym::Dd);
            self.single_mode = true;
            return true;
        }

        if self.buffer[pos].cseq == Some(ConSeq::Dd) {
            self.mark_change(pos);
            self.buffer[pos].cseq = Some(ConSeq::D);
            self.buffer[pos].vn_sym = Some(VnSym::D);
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
            return true;
        }

        self.process_append(ev)
    }

    fn process_map_char(&mut self, ev: KeyEvent, mapped_sym: VnSym, mapped_caps: bool) -> bool {
        let mapped_ev = KeyEvent {
            action: KeyAction::MapChar {
                sym: mapped_sym,
                caps: mapped_caps,
            },
            ch_type: CharType::Vn,
            vn_sym: Some(mapped_sym),
            caps: mapped_caps,
            ch: ev.ch,
        };
        self.process_append(mapped_ev);

        if let Some(last) = self.buffer.last() {
            if !matches!(last.form, WordForm::Empty | WordForm::NonVn) {
                return true;
            }
        }
        if self.buffer.is_empty() {
            return false;
        }

        // Mapped char didn't fit cleanly — pop it and check undo (e.g., ww -> w, [[ -> [)
        self.buffer.pop();
        let mut undo = false;

        if let Some(prev) = self.buffer.last().copied() {
            if !matches!(prev.form, WordForm::Empty | WordForm::NonVn)
                && prev.vn_sym == Some(mapped_sym)
                && prev.caps == mapped_caps
            {
                let cur = self.buffer.len() - 1;
                if prev.form != WordForm::C {
                    if let Some(v_off) = prev.v_offset {
                        let v_end = cur - v_off;
                        if let Some(vs) = self.buffer[v_end].vseq {
                            let v_start = v_end + 1 - vs.info().len;
                            let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == cur);
                            let tone = self.buffer[cur_tone_pos].tone;
                            self.mark_change(cur);
                            self.buffer.pop();

                            if tone != 0 {
                                if let Some(new_last) = self.buffer.last() {
                                    if matches!(new_last.form, WordForm::V | WordForm::Cv) {
                                        if let Some(new_vs) = new_last.vseq {
                                            let new_tone_pos =
                                                v_start + self.get_tone_position(new_vs, true);
                                            if new_tone_pos != cur_tone_pos {
                                                self.mark_change(new_tone_pos);
                                                self.buffer[new_tone_pos].tone = tone;
                                                if cur_tone_pos < self.buffer.len() {
                                                    self.mark_change(cur_tone_pos);
                                                    self.buffer[cur_tone_pos].tone = 0;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            self.mark_change(cur);
                            self.buffer.pop();
                        }
                    } else {
                        self.mark_change(cur);
                        self.buffer.pop();
                    }
                } else {
                    self.mark_change(cur);
                    self.buffer.pop();
                }
                undo = true;
            }
        }

        let raw_ev = raw_symbol_event(ev.ch);
        let ret = self.process_append(raw_ev);
        if undo {
            self.single_mode = false;
            self.reverted = true;
            return true;
        }
        ret
    }

    fn process_telex_w(&mut self, ev: KeyEvent) -> bool {
        let caps = ev.ch.is_ascii_uppercase();
        if self.used_as_map_char {
            let ret = self.process_map_char(ev, VnSym::Uh, caps);
            if !ret {
                self.buffer.pop();
                self.used_as_map_char = false;
                let hook_ev = KeyEvent {
                    action: KeyAction::HookAll,
                    ..ev
                };
                return self.process_hook(hook_ev);
            }
            return true;
        }

        let hook_ev = KeyEvent {
            action: KeyAction::HookAll,
            ..ev
        };
        self.used_as_map_char = false;
        let ret = self.process_hook(hook_ev);
        if !ret {
            self.buffer.pop();
            self.used_as_map_char = true;
            return self.process_map_char(ev, VnSym::Uh, caps);
        }
        true
    }

    fn process_append(&mut self, ev: KeyEvent) -> bool {
        match ev.ch_type {
            CharType::Reset => {
                self.reset();
                false
            }
            CharType::WordBreak => {
                self.single_mode = false;
                self.used_as_map_char = false;
                self.process_word_end(ev)
            }
            CharType::NonVn => {
                self.buffer.push(WordEntry {
                    form: WordForm::NonVn,
                    c1_offset: None,
                    v_offset: None,
                    c2_offset: None,
                    vseq: None,
                    cseq: None,
                    caps: ev.caps,
                    tone: 0,
                    vn_sym: ev.vn_sym,
                    raw_char: ev.ch,
                });
                false
            }
            CharType::Vn => {
                let Some(sym) = ev.vn_sym else {
                    return false;
                };
                if sym.is_vowel() {
                    // Process 'u' after 'q' and 'i' after 'g' as consonants ("qu", "gi")
                    if let Some(last) = self.buffer.last() {
                        if last.form == WordForm::C
                            && ((last.cseq == Some(ConSeq::Q) && sym == VnSym::U)
                                || (last.cseq == Some(ConSeq::G) && sym == VnSym::I))
                        {
                            return self.append_consonant(ev, sym);
                        }
                    }
                    return self.append_vowel(ev, sym);
                }
                self.append_consonant(ev, sym)
            }
        }
    }

    fn append_vowel(&mut self, ev: KeyEvent, sym: VnSym) -> bool {
        let mut entry = WordEntry {
            form: WordForm::V,
            c1_offset: None,
            v_offset: Some(0),
            c2_offset: None,
            vseq: lookup_vseq(Some(sym), None, None),
            cseq: None,
            caps: ev.caps,
            tone: 0,
            vn_sym: Some(sym),
            raw_char: ev.ch,
        };

        if self.buffer.is_empty() {
            self.buffer.push(entry);
            return false;
        }

        let prev_idx = self.buffer.len() - 1;
        let prev = self.buffer[prev_idx];

        match prev.form {
            WordForm::Empty => {
                self.buffer.push(entry);
            }
            WordForm::NonVn | WordForm::Cvc | WordForm::Vc => {
                entry.form = WordForm::NonVn;
                entry.v_offset = None;
                entry.vseq = None;
                self.buffer.push(entry);
            }
            WordForm::V | WordForm::Cv => {
                let Some(vs) = prev.vseq else {
                    entry.form = WordForm::NonVn;
                    entry.v_offset = None;
                    entry.vseq = None;
                    self.buffer.push(entry);
                    return false;
                };
                let prev_v_start = prev_idx + 1 - vs.info().len;
                let prev_tone_pos = prev_v_start + self.get_tone_position(vs, true);
                let tone = self.buffer[prev_tone_pos].tone;

                let mut new_vs = match vs.info().len {
                    3 => None,
                    2 => lookup_vseq(vs.info().v[0], vs.info().v[1], Some(sym)),
                    _ => lookup_vseq(vs.info().v[0], Some(sym), None),
                };

                if let (Some(nvs), WordForm::Cv) = (new_vs, prev.form) {
                    let cs = prev.c1_offset.and_then(|o| self.buffer[prev_idx - o].cseq);
                    if !is_valid_cv(cs, Some(nvs)) {
                        new_vs = None;
                    }
                }

                let Some(nvs) = new_vs else {
                    entry.form = WordForm::NonVn;
                    entry.v_offset = None;
                    entry.vseq = None;
                    self.buffer.push(entry);
                    return false;
                };

                entry.form = prev.form;
                entry.c1_offset = if prev.form == WordForm::Cv {
                    prev.c1_offset.map(|o| o + 1)
                } else {
                    None
                };
                entry.v_offset = Some(0);
                entry.vseq = Some(nvs);
                self.buffer.push(entry);

                if tone != 0 {
                    let new_tone_pos = prev_v_start + self.get_tone_position(nvs, true);
                    if new_tone_pos != prev_tone_pos {
                        self.mark_change(prev_tone_pos);
                        self.buffer[prev_tone_pos].tone = 0;
                        self.mark_change(new_tone_pos);
                        self.buffer[new_tone_pos].tone = tone;
                        return true;
                    }
                }
            }
            WordForm::C => {
                let new_vs = lookup_vseq(Some(sym), None, None);
                let cs = prev.cseq;
                if !is_valid_cv(cs, new_vs) {
                    entry.form = WordForm::NonVn;
                    entry.v_offset = None;
                    entry.vseq = None;
                    self.buffer.push(entry);
                    return false;
                }
                entry.form = WordForm::Cv;
                entry.c1_offset = Some(1);
                entry.v_offset = Some(0);
                entry.vseq = new_vs;

                if cs == Some(ConSeq::Gi) && prev.tone != 0 {
                    entry.tone = prev.tone;
                    self.buffer.push(entry);
                    self.mark_change(prev_idx);
                    self.buffer[prev_idx].tone = 0;
                    return true;
                }
                self.buffer.push(entry);
            }
        }

        false
    }

    fn append_consonant(&mut self, ev: KeyEvent, sym: VnSym) -> bool {
        let mut entry = WordEntry {
            form: WordForm::C,
            c1_offset: Some(0),
            v_offset: None,
            c2_offset: None,
            vseq: None,
            cseq: lookup_cseq(Some(sym), None, None),
            caps: ev.caps,
            tone: 0,
            vn_sym: Some(sym),
            raw_char: ev.ch,
        };

        if self.buffer.is_empty() {
            self.buffer.push(entry);
            return false;
        }

        let prev_idx = self.buffer.len() - 1;
        let prev = self.buffer[prev_idx];

        match prev.form {
            WordForm::NonVn => {
                entry.form = WordForm::NonVn;
                entry.c1_offset = None;
                entry.cseq = None;
                self.buffer.push(entry);
                false
            }
            WordForm::Empty => {
                self.buffer.push(entry);
                false
            }
            WordForm::V | WordForm::Cv => {
                let Some(vs) = prev.vseq else {
                    entry.form = WordForm::NonVn;
                    entry.c1_offset = None;
                    entry.cseq = None;
                    self.buffer.push(entry);
                    return false;
                };
                let new_vs = if matches!(vs, VowelSeq::Uoh | VowelSeq::Uho) {
                    VowelSeq::Uhoh
                } else {
                    vs
                };
                let c1 = prev.c1_offset.and_then(|o| self.buffer[prev_idx - o].cseq);
                let new_cs = lookup_cseq(Some(sym), None, None);

                let mut complex_event = false;
                if is_valid_cvc(c1, Some(new_vs), new_cs) {
                    if vs == VowelSeq::Uho {
                        self.mark_change(prev_idx);
                        self.buffer[prev_idx].vn_sym = Some(VnSym::Oh);
                        self.buffer[prev_idx].vseq = Some(VowelSeq::Uhoh);
                        complex_event = true;
                    } else if vs == VowelSeq::Uoh && prev_idx >= 1 {
                        self.mark_change(prev_idx - 1);
                        self.buffer[prev_idx - 1].vn_sym = Some(VnSym::Uh);
                        self.buffer[prev_idx - 1].vseq = Some(VowelSeq::Uh);
                        self.buffer[prev_idx].vseq = Some(VowelSeq::Uhoh);
                        complex_event = true;
                    }

                    if prev.form == WordForm::V {
                        entry.form = WordForm::Vc;
                        entry.c1_offset = None;
                        entry.c2_offset = Some(0);
                        entry.v_offset = Some(1);
                    } else {
                        entry.form = WordForm::Cvc;
                        entry.c1_offset = prev.c1_offset.map(|o| o + 1);
                        entry.c2_offset = Some(0);
                        entry.v_offset = Some(1);
                    }
                    entry.cseq = new_cs;
                    self.buffer.push(entry);

                    let old_idx = prev_idx + 1 - vs.info().len + self.get_tone_position(vs, true);
                    if self.buffer[old_idx].tone != 0 {
                        let new_idx =
                            prev_idx + 1 - new_vs.info().len + self.get_tone_position(new_vs, false);
                        if new_idx != old_idx {
                            let tone = self.buffer[old_idx].tone;
                            self.mark_change(new_idx);
                            self.buffer[new_idx].tone = tone;
                            self.mark_change(old_idx);
                            self.buffer[old_idx].tone = 0;
                            return true;
                        }
                    }
                    return complex_event;
                }

                entry.form = WordForm::NonVn;
                entry.c1_offset = None;
                entry.cseq = None;
                self.buffer.push(entry);
                false
            }
            WordForm::C | WordForm::Vc | WordForm::Cvc => {
                let Some(cs) = prev.cseq else {
                    entry.form = WordForm::NonVn;
                    entry.c1_offset = None;
                    entry.cseq = None;
                    self.buffer.push(entry);
                    return false;
                };
                let mut new_cs = match cs.info().len {
                    3 => None,
                    2 => lookup_cseq(cs.info().c[0], cs.info().c[1], Some(sym)),
                    _ => lookup_cseq(cs.info().c[0], Some(sym), None),
                };

                if let Some(ncs) = new_cs {
                    if matches!(prev.form, WordForm::Vc | WordForm::Cvc) {
                        let c1 = prev.c1_offset.and_then(|o| self.buffer[prev_idx - o].cseq);
                        let vs = prev.v_offset.and_then(|o| self.buffer[prev_idx - o].vseq);
                        if !is_valid_cvc(c1, vs, Some(ncs)) {
                            new_cs = None;
                        }
                    }
                }

                if let Some(ncs) = new_cs {
                    match prev.form {
                        WordForm::C => {
                            entry.form = WordForm::C;
                            entry.c1_offset = Some(0);
                            entry.c2_offset = None;
                            entry.v_offset = None;
                        }
                        WordForm::Vc => {
                            entry.form = WordForm::Vc;
                            entry.c1_offset = None;
                            entry.c2_offset = Some(0);
                            entry.v_offset = prev.v_offset.map(|o| o + 1);
                        }
                        WordForm::Cvc => {
                            entry.form = WordForm::Cvc;
                            entry.c1_offset = prev.c1_offset.map(|o| o + 1);
                            entry.c2_offset = Some(0);
                            entry.v_offset = prev.v_offset.map(|o| o + 1);
                        }
                        _ => {}
                    }
                    entry.cseq = Some(ncs);
                } else {
                    entry.form = WordForm::NonVn;
                    entry.c1_offset = None;
                    entry.cseq = None;
                }
                self.buffer.push(entry);
                false
            }
        }
    }

    fn process_no_spell_check(&mut self, ev: KeyEvent) -> bool {
        let cur = self.buffer.len() - 1;
        let sym = self.buffer[cur].vn_sym;
        if let Some(s) = sym {
            if s.is_vowel() {
                self.buffer[cur].form = WordForm::V;
                self.buffer[cur].v_offset = Some(0);
                self.buffer[cur].vseq = lookup_vseq(Some(s), None, None);
                self.buffer[cur].c1_offset = None;
                self.buffer[cur].c2_offset = None;
            } else {
                self.buffer[cur].form = WordForm::C;
                self.buffer[cur].c1_offset = Some(0);
                self.buffer[cur].c2_offset = None;
                self.buffer[cur].v_offset = None;
                self.buffer[cur].cseq = lookup_cseq(Some(s), None, None);
            }
        }
        if ev.action == KeyAction::Normal && ev.ch.is_ascii_alphabetic() {
            return false;
        }
        self.mark_change(cur);
        true
    }

    fn process_word_end(&mut self, ev: KeyEvent) -> bool {
        if !self.options.spell_check
            || self.single_mode
            || self.buffer.is_empty()
            || self.key_restoring
        {
            self.push_word_break(ev);
            return false;
        }

        let mut restored_text = None;
        if self.options.auto_restore_non_vn && self.last_word_is_non_vn() {
            if let Some(raw) = self.restore_key_strokes() {
                self.key_restored = true;
                let mut full = raw;
                full.push(ev.ch);
                restored_text = Some(full);
            }
        }

        self.push_word_break(ev);

        if let Some(full) = restored_text {
            self.override_output = Some(full);
            return true;
        }
        false
    }

    fn push_word_break(&mut self, ev: KeyEvent) {
        self.buffer.push(WordEntry {
            form: WordForm::Empty,
            c1_offset: None,
            v_offset: None,
            c2_offset: None,
            vseq: None,
            cseq: None,
            caps: ev.caps,
            tone: 0,
            vn_sym: ev.vn_sym,
            raw_char: ev.ch,
        });
    }

    fn last_word_is_non_vn(&self) -> bool {
        let Some(last) = self.buffer.last() else {
            return false;
        };
        let cur = self.buffer.len() - 1;
        match last.form {
            WordForm::NonVn => true,
            WordForm::Empty | WordForm::C => false,
            WordForm::V | WordForm::Cv => !last.vseq.map(|v| v.info().complete).unwrap_or(false),
            WordForm::Vc | WordForm::Cvc => {
                let Some(v_off) = last.v_offset else {
                    return true;
                };
                let v_idx = cur - v_off;
                let Some(vs) = self.buffer[v_idx].vseq else {
                    return true;
                };
                if !vs.info().complete {
                    return true;
                }
                let cs = last.cseq;
                let c1 = last.c1_offset.and_then(|o| self.buffer[cur - o].cseq);
                if !is_valid_cvc(c1, Some(vs), cs) {
                    return true;
                }
                let tone_pos = (v_idx + 1 - vs.info().len) + self.get_tone_position(vs, false);
                let tone = self.buffer[tone_pos].tone;
                if matches!(
                    cs,
                    Some(ConSeq::C | ConSeq::Ch | ConSeq::P | ConSeq::T)
                ) && matches!(tone, 2 | 3 | 4)
                {
                    return true;
                }
                false
            }
        }
    }

    fn last_word_has_vn_mark(&self) -> bool {
        for entry in self.buffer.iter().rev() {
            if entry.form == WordForm::Empty {
                break;
            }
            if let Some(sym) = entry.vn_sym {
                if sym.is_vowel() && entry.tone != 0 {
                    return true;
                }
                if sym.has_diacritic() {
                    return true;
                }
            }
        }
        false
    }

    fn restore_key_strokes(&mut self) -> Option<String> {
        if !self.last_word_has_vn_mark() {
            return None;
        }

        let mut key_start = self.key_strokes.len();
        let mut any_converted = false;
        while key_start > 0 && self.key_strokes[key_start - 1].ch_type != CharType::WordBreak {
            key_start -= 1;
            if self.key_strokes[key_start].converted {
                any_converted = true;
            }
        }
        if !any_converted {
            return None;
        }

        while let Some(last) = self.buffer.last() {
            if last.form == WordForm::Empty {
                break;
            }
            self.buffer.pop();
        }
        self.mark_change(self.buffer.len());

        let mut raw = String::new();
        self.key_restoring = true;
        for idx in key_start..self.key_strokes.len() {
            let ch = self.key_strokes[idx].ch;
            raw.push(ch);
            self.key_strokes[idx].converted = false;
            let sym_ev = raw_symbol_event(ch);
            self.process_append(sym_ev);
        }
        self.key_restoring = false;

        Some(raw)
    }
}

fn pop_chars(s: &mut String, count: usize) {
    for _ in 0..count {
        s.pop();
    }
}
