// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Virtual keyboard (`uinput`) that types on the `unikeyvn` XKB layout.

use crate::keymap::{ascii_to_keycode, ModifierState};
use anyhow::{Context, Result};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode};
use std::collections::BTreeSet;
use std::thread;
use std::time::Duration;

pub const VIRTUAL_DEVICE_NAME: &str = "unikey-rs virtual keyboard";
pub const VIRTUAL_VENDOR_ID: u16 = 0x1209;
pub const VIRTUAL_PRODUCT_ID: u16 = 0x554B;

pub struct Emitter {
    virtual_kb: VirtualDevice,
    key_delay: Duration,
    fix_autocomplete: bool,
    /// Keys currently held down on the virtual keyboard.
    held: BTreeSet<u16>,
}

impl Emitter {
    pub fn new(key_delay_us: u64, fix_autocomplete: bool) -> Result<Self> {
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
            fix_autocomplete,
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
    /// second press of a held key, which would swallow letter / Backspace taps,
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

    /// Emit `backspaces` Backspace taps followed by UTF-8 `text` .
    pub fn emit_replacement(
        &mut self,
        backspaces: usize,
        text: &str,
        mods: &ModifierState,
    ) -> Result<()> {
        self.release_held_keys()?;

        // Temporarily release physical Shift if held so Backspace / letters aren't corrupted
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

        // Address and search bars keep an inline suggestion selected, which the first
        // Backspace would delete instead of the letter. A space replaces the selection,
        // then one extra Backspace removes the space.
        let mut backspaces = backspaces;
        if self.fix_autocomplete && backspaces > 0 {
            self.tap_key(KeyCode::KEY_SPACE)?;
            backspaces += 1;
        }

        for _ in 0..backspaces {
            self.tap_key(KeyCode::KEY_BACKSPACE)?;
        }

        if !text.is_empty() {
            if text.is_ascii() {
                self.emit_ascii_str(text, mods.caps_lock)?;
            } else {
                self.emit_via_xkb(text, mods.caps_lock)?;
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
}
