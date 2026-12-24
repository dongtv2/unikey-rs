// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Virtual keyboard (`uinput`) + Unicode output backend for GNOME Wayland & Warp.

use crate::config::OutputMode;
use crate::keymap::{ascii_to_keycode, ModifierState};
use anyhow::{Context, Result};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode};
use std::collections::BTreeSet;
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

pub const VIRTUAL_DEVICE_NAME: &str = "unikey-rs virtual keyboard";
pub const VIRTUAL_VENDOR_ID: u16 = 0x1209;
pub const VIRTUAL_PRODUCT_ID: u16 = 0x554B;

pub struct Emitter {
    virtual_kb: VirtualDevice,
    key_delay: Duration,
    clipboard_delay: Duration,
    /// Keys currently held down on the virtual keyboard.
    held: BTreeSet<u16>,
}

impl Emitter {
    pub fn new(key_delay_us: u64, clipboard_delay_ms: u64) -> Result<Self> {
        let mut keys = AttributeSet::<KeyCode>::new();
        for code in 1u16..=248 {
            keys.insert(KeyCode::new(code));
        }

        let virtual_kb = VirtualDevice::builder()
            .context("Failed to open /dev/uinput — ensure udev rule & input group are active")?
            .name(VIRTUAL_DEVICE_NAME)
            .input_id(InputId::new(
                BusType::BUS_VIRTUAL,
                VIRTUAL_VENDOR_ID,
                VIRTUAL_PRODUCT_ID,
                1,
            ))
            .with_keys(&keys)
            .context("Failed to register keys on virtual uinput keyboard")?
            .build()
            .context("Failed to build virtual uinput keyboard")?;

        // Give Wayland/libinput a brief moment to register the new virtual keyboard
        thread::sleep(Duration::from_millis(100));

        Ok(Self {
            virtual_kb,
            key_delay: Duration::from_micros(key_delay_us),
            clipboard_delay: Duration::from_millis(clipboard_delay_ms),
            held: BTreeSet::new(),
        })
    }

    pub fn forward_event(&mut self, ev: InputEvent) -> Result<()> {
        self.virtual_kb.emit(&[ev])?;
        if ev.event_type() == EventType::KEY {
            self.track(ev.code(), ev.value());
        }
        Ok(())
    }

    fn track(&mut self, code: u16, value: i32) {
        if value == 0 {
            self.held.remove(&code);
        } else {
            self.held.insert(code);
        }
    }

    /// Fast typing leaves earlier letters still physically down. The kernel drops a
    /// second press of a held key, which would swallow hex digits / Backspace taps,
    /// so release everything except Shift (handled separately) before injecting.
    fn release_held_keys(&mut self) -> Result<()> {
        let shifts = [KeyCode::KEY_LEFTSHIFT.code(), KeyCode::KEY_RIGHTSHIFT.code()];
        let held: Vec<u16> = self.held.iter().copied().filter(|c| !shifts.contains(c)).collect();
        for code in held {
            self.emit_key(KeyCode::new(code), 0)?;
        }
        Ok(())
    }

    /// Release every key held on the virtual keyboard.
    pub fn release_all(&mut self) -> Result<()> {
        for code in self.held.clone() {
            self.emit_key(KeyCode::new(code), 0)?;
        }
        Ok(())
    }

    pub fn emit_key(&mut self, key: KeyCode, value: i32) -> Result<()> {
        let ev = InputEvent::new(EventType::KEY.0, key.code(), value);
        self.virtual_kb.emit(&[ev])?;
        self.track(key.code(), value);
        Ok(())
    }

    pub fn tap_key(&mut self, key: KeyCode) -> Result<()> {
        self.emit_key(key, 1)?;
        thread::sleep(self.key_delay);
        self.emit_key(key, 0)?;
        thread::sleep(self.key_delay);
        Ok(())
    }

    /// Emit `backspaces` Backspace taps followed by UTF-8 `text` using the chosen `OutputMode`.
    pub fn emit_replacement(
        &mut self,
        backspaces: usize,
        text: &str,
        mode: OutputMode,
        mods: &ModifierState,
    ) -> Result<()> {
        self.release_held_keys()?;

        // Temporarily release physical Shift if held so Backspace / Ctrl+Shift+U / ASCII aren't corrupted
        let release_lshift = mods.left_shift;
        let release_rshift = mods.right_shift;
        if release_lshift {
            self.emit_key(KeyCode::KEY_LEFTSHIFT, 0)?;
        }
        if release_rshift {
            self.emit_key(KeyCode::KEY_RIGHTSHIFT, 0)?;
        }
        if release_lshift || release_rshift {
            thread::sleep(self.key_delay);
        }

        for _ in 0..backspaces {
            self.tap_key(KeyCode::KEY_BACKSPACE)?;
        }

        if !text.is_empty() {
            if text.is_ascii() {
                self.emit_ascii_str(text, mods.caps_lock)?;
            } else {
                match mode {
                    OutputMode::Xkb => self.emit_via_xkb(text, mods.caps_lock)?,
                    OutputMode::Hex => self.emit_via_unicode_hex(text, mods.caps_lock)?,
                    OutputMode::Warp => self.emit_via_wayland_clipboard(text, true)?,
                    OutputMode::Clipboard => self.emit_via_wayland_clipboard(text, false)?,
                }
            }
        }

        // Restore physical Shift state if user is still holding Shift
        if release_lshift {
            self.emit_key(KeyCode::KEY_LEFTSHIFT, 1)?;
        }
        if release_rshift {
            self.emit_key(KeyCode::KEY_RIGHTSHIFT, 1)?;
        }
        Ok(())
    }

    fn emit_ascii_str(&mut self, text: &str, caps_lock: bool) -> Result<()> {
        for ch in text.chars() {
            if let Some((kc, needs_shift)) = ascii_to_keycode(ch) {
                let effective_shift = if ch.is_ascii_alphabetic() {
                    needs_shift ^ caps_lock
                } else {
                    needs_shift
                };
                if effective_shift {
                    self.emit_key(KeyCode::KEY_LEFTSHIFT, 1)?;
                    thread::sleep(self.key_delay);
                }
                self.tap_key(kc)?;
                if effective_shift {
                    self.emit_key(KeyCode::KEY_LEFTSHIFT, 0)?;
                    thread::sleep(self.key_delay);
                }
            }
        }
        Ok(())
    }

    /// Type each character as a keystroke on the `unikeyvn` layout.
    fn emit_via_xkb(&mut self, text: &str, caps_lock: bool) -> Result<()> {
        for ch in text.chars() {
            let Some(stroke) = crate::xkb::lookup(ch) else {
                let mut buf = [0u8; 4];
                self.emit_ascii_str(ch.encode_utf8(&mut buf), caps_lock)?;
                continue;
            };
            // The layout's key type lets CapsLock invert Shift, like a plain letter.
            let modifiers = [
                (stroke.level3, crate::xkb::LEVEL3_KEY),
                (stroke.level5, crate::xkb::LEVEL5_KEY),
                (stroke.upper ^ caps_lock, KeyCode::KEY_LEFTSHIFT),
            ];
            for (_, key) in modifiers.iter().filter(|m| m.0) {
                self.emit_key(*key, 1)?;
            }
            thread::sleep(self.key_delay);
            self.tap_key(stroke.key)?;
            for (_, key) in modifiers.iter().filter(|m| m.0) {
                self.emit_key(*key, 0)?;
            }
            thread::sleep(self.key_delay);
        }
        Ok(())
    }

    /// Emit text using GTK/GNOME Wayland `Ctrl+Shift+U` + hex codepoint + `Space` for non-ASCII chars.
    fn emit_via_unicode_hex(&mut self, text: &str, caps_lock: bool) -> Result<()> {
        for ch in text.chars() {
            if ch.is_ascii() {
                let mut buf = [0u8; 4];
                self.emit_ascii_str(ch.encode_utf8(&mut buf), caps_lock)?;
            } else {
                let hex = format!("{:x}", ch as u32);
                self.emit_key(KeyCode::KEY_LEFTCTRL, 1)?;
                self.emit_key(KeyCode::KEY_LEFTSHIFT, 1)?;
                thread::sleep(self.key_delay);
                self.tap_key(KeyCode::KEY_U)?;
                self.emit_key(KeyCode::KEY_LEFTSHIFT, 0)?;
                self.emit_key(KeyCode::KEY_LEFTCTRL, 0)?;
                thread::sleep(self.key_delay);

                for digit in hex.chars() {
                    if let Some((kc, _)) = ascii_to_keycode(digit) {
                        self.tap_key(kc)?;
                    }
                }
                self.tap_key(KeyCode::KEY_SPACE)?;
            }
        }
        Ok(())
    }

    /// Emit UTF-8 text via Wayland clipboard (`wl-copy`) + `Ctrl+Shift+V` (Warp/terminals) or `Ctrl+V`.
    /// Best-effort saves & restores previous plain-text clipboard content.
    fn emit_via_wayland_clipboard(&mut self, text: &str, shift_paste: bool) -> Result<()> {
        let saved = Command::new("wl-paste")
            .args(["--no-newline", "--type", "text/plain;charset=utf-8"])
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout);

        let mut child = Command::new("wl-copy")
            .arg("--type")
            .arg("text/plain;charset=utf-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("wl-copy not found — install `wl-clipboard` for Warp/clipboard output mode")?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        let _ = child.wait();
        thread::sleep(self.clipboard_delay);

        // Trigger paste shortcut
        self.emit_key(KeyCode::KEY_LEFTCTRL, 1)?;
        if shift_paste {
            self.emit_key(KeyCode::KEY_LEFTSHIFT, 1)?;
        }
        thread::sleep(self.key_delay);
        self.tap_key(KeyCode::KEY_V)?;
        if shift_paste {
            self.emit_key(KeyCode::KEY_LEFTSHIFT, 0)?;
        }
        self.emit_key(KeyCode::KEY_LEFTCTRL, 0)?;

        // Restore previous clipboard asynchronously after app finishes reading paste
        if let Some(prev) = saved {
            let restore_delay = self.clipboard_delay * 4;
            thread::spawn(move || {
                thread::sleep(restore_delay);
                if let Ok(mut c) = Command::new("wl-copy")
                    .arg("--type")
                    .arg("text/plain;charset=utf-8")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    if let Some(mut stdin) = c.stdin.take() {
                        let _ = stdin.write_all(&prev);
                    }
                    let _ = c.wait();
                }
            });
        }
        Ok(())
    }
}
