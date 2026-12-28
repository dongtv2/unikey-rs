// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! C interface over `unikey-core`, so the Swift InputMethodKit front-end can reuse the
//! Rust engine. Every function is `unsafe` at the boundary only; the engine itself is safe.

use std::os::raw::{c_char, c_int};
use unikey_core::input::{classify_char, CharType};
use unikey_core::{Engine, ProcessResult};
use unikey_platform::config::{AppConfig, InputMethodArg};

pub struct UnikeyEngine {
    engine: Engine,
}

const METHODS: [InputMethodArg; 4] = [
    InputMethodArg::Telex,
    InputMethodArg::SimpleTelex,
    InputMethodArg::SimpleTelex2,
    InputMethodArg::Vni,
];

fn load_config() -> AppConfig {
    AppConfig::load_or_default().unwrap_or_default()
}

/// Copy `res` into the caller's buffer. Returns 1 if the engine consumed the key.
///
/// # Safety
/// `backspaces` must be valid for writes and `out` valid for `cap` bytes (or `cap` is 0).
unsafe fn write_result(
    res: ProcessResult,
    backspaces: *mut usize,
    out: *mut c_char,
    cap: usize,
) -> c_int {
    if !backspaces.is_null() {
        *backspaces = res.backspaces;
    }
    if !out.is_null() && cap > 0 {
        let bytes = res.text.as_bytes();
        // Never cut a UTF-8 sequence in half.
        let mut n = bytes.len().min(cap - 1);
        while n > 0 && n < bytes.len() && (bytes[n] & 0xC0) == 0x80 {
            n -= 1;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast::<u8>(), n);
        *out.add(n) = 0;
    }
    c_int::from(res.consumed)
}

#[no_mangle]
pub extern "C" fn unikey_engine_new() -> *mut UnikeyEngine {
    let engine = Engine::new(load_config().engine_options());
    Box::into_raw(Box::new(UnikeyEngine { engine }))
}

/// # Safety
/// `engine` must come from `unikey_engine_new` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn unikey_engine_free(engine: *mut UnikeyEngine) {
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

/// # Safety
/// `engine` must be a live pointer from `unikey_engine_new`.
#[no_mangle]
pub unsafe extern "C" fn unikey_engine_reload(engine: *mut UnikeyEngine) {
    if let Some(e) = engine.as_mut() {
        e.engine.set_options(load_config().engine_options());
    }
}

/// # Safety
/// `engine` must be a live pointer from `unikey_engine_new`.
#[no_mangle]
pub unsafe extern "C" fn unikey_engine_reset(engine: *mut UnikeyEngine) {
    if let Some(e) = engine.as_mut() {
        e.engine.reset();
    }
}

/// # Safety
/// `engine` must be live; `backspaces` writable; `out` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn unikey_engine_process_char(
    engine: *mut UnikeyEngine,
    ch: u32,
    backspaces: *mut usize,
    out: *mut c_char,
    cap: usize,
) -> c_int {
    let (Some(e), Some(c)) = (engine.as_mut(), char::from_u32(ch)) else {
        return 0;
    };
    write_result(e.engine.process_char(c), backspaces, out, cap)
}

/// # Safety
/// `engine` must be live; `backspaces` writable; `out` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn unikey_engine_process_backspace(
    engine: *mut UnikeyEngine,
    backspaces: *mut usize,
    out: *mut c_char,
    cap: usize,
) -> c_int {
    let Some(e) = engine.as_mut() else {
        return 0;
    };
    write_result(e.engine.process_backspace(), backspaces, out, cap)
}

#[no_mangle]
pub extern "C" fn unikey_char_ends_word(ch: u32) -> c_int {
    let Some(c) = char::from_u32(ch) else {
        return 1;
    };
    c_int::from(matches!(
        classify_char(c),
        CharType::WordBreak | CharType::Reset
    ))
}

#[no_mangle]
pub extern "C" fn unikey_config_input_method() -> c_int {
    let m = load_config().input_method;
    METHODS.iter().position(|x| *x == m).unwrap_or(0) as c_int
}

#[no_mangle]
pub extern "C" fn unikey_config_modern_tone() -> c_int {
    c_int::from(load_config().modern_tone)
}

#[no_mangle]
pub extern "C" fn unikey_config_set_input_method(method: c_int) {
    if let Some(m) = METHODS.get(method as usize) {
        let mut cfg = load_config();
        cfg.input_method = *m;
        let _ = cfg.save_input_method();
    }
}

#[no_mangle]
pub extern "C" fn unikey_config_set_modern_tone(modern: c_int) {
    let mut cfg = load_config();
    cfg.modern_tone = modern != 0;
    let _ = cfg.save_modern_tone();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    fn feed(e: *mut UnikeyEngine, text: &str) -> String {
        let mut doc = String::new();
        let mut buf = [0 as c_char; 64];
        for ch in text.chars() {
            let mut bs = 0usize;
            let consumed = unsafe {
                unikey_engine_process_char(e, ch as u32, &mut bs, buf.as_mut_ptr(), buf.len())
            };
            if consumed == 1 {
                for _ in 0..bs {
                    doc.pop();
                }
                doc.push_str(unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap());
            } else {
                doc.push(ch);
            }
        }
        doc
    }

    #[test]
    fn types_vietnamese_through_the_c_api() {
        let e = unikey_engine_new();
        assert_eq!(feed(e, "tieesng vieetj "), "tiếng việt ");
        unsafe { unikey_engine_free(e) };
    }

    #[test]
    fn word_end_characters() {
        assert_eq!(unikey_char_ends_word(' ' as u32), 1);
        assert_eq!(unikey_char_ends_word(',' as u32), 1);
        assert_eq!(unikey_char_ends_word('a' as u32), 0);
    }

    #[test]
    fn small_buffer_never_splits_a_character() {
        let e = unikey_engine_new();
        let mut buf = [1 as c_char; 3]; // room for 2 bytes + NUL: "ế" needs 3
        let mut bs = 0usize;
        for ch in "tiee".chars() {
            unsafe {
                unikey_engine_process_char(e, ch as u32, &mut bs, buf.as_mut_ptr(), buf.len())
            };
        }
        let s = unsafe { CStr::from_ptr(buf.as_ptr()) };
        assert!(s.to_str().is_ok());
        unsafe { unikey_engine_free(e) };
    }
}
