// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! CGEventTap front-end: intercepts key presses, asks the [`Handler`], and types the
//! replacement text with synthetic events.

use crate::handler::{vk, Action, KeyEvent};
use crate::state::State;
use anyhow::{anyhow, Result};
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, CallbackResult, EventField,
};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Stamped on every event we post so the tap ignores its own output.
const OWN_EVENT: i64 = 0x554E_4B59; // "UNKY"
const SPACE: u16 = 0x31;
/// `CGEventKeyboardSetUnicodeString` carries at most 20 UTF-16 units.
const MAX_UNITS_PER_EVENT: usize = 16;

pub const PERMISSION_HELP: &str = "Không tạo được event tap: ứng dụng chưa được phép điều khiển \
bàn phím. Cấp quyền tại Cài đặt hệ thống > Quyền riêng tư & Bảo mật:\n  \
- macOS 27: mục \"System & App Protection Override\" > Override System Protections\n  \
- macOS cũ hơn: Trợ năng (Accessibility) và Giám sát đầu vào (Input Monitoring)\n\
Nếu macOS không giữ quyền cho Unikey-RS.app, chạy từ Terminal: packaging/macos/unikey-bg.sh start";

fn notify(enabled: bool, body: &str) {
    if !enabled {
        return;
    }
    let script = format!("display notification \"{body}\" with title \"Unikey-RS\"");
    let _ = Command::new("osascript")
        .args(["-e", &script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

struct Poster {
    source: CGEventSource,
    delay: Duration,
}

impl Poster {
    fn new(delay_us: u64) -> Option<Self> {
        Some(Self {
            source: CGEventSource::new(CGEventSourceStateID::HIDSystemState).ok()?,
            delay: Duration::from_micros(delay_us),
        })
    }

    fn post(&self, keycode: u16, down: bool, text: Option<&str>) {
        let Ok(ev) = CGEvent::new_keyboard_event(self.source.clone(), keycode, down) else {
            return;
        };
        // Physical Shift/Option must not turn our Backspace or letters into something else.
        ev.set_flags(CGEventFlags::empty());
        if let Some(text) = text {
            ev.set_string(text);
        }
        ev.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, OWN_EVENT);
        ev.post(CGEventTapLocation::HID);
    }

    fn tap_key(&self, keycode: u16) {
        self.post(keycode, true, None);
        self.post(keycode, false, None);
        self.pause();
    }

    fn type_text(&self, text: &str) {
        let chars: Vec<char> = text.chars().collect();
        for chunk in chars.chunks(MAX_UNITS_PER_EVENT / 2) {
            let s: String = chunk.iter().collect();
            self.post(0, true, Some(&s));
            self.post(0, false, Some(&s));
            self.pause();
        }
    }

    fn pause(&self) {
        if !self.delay.is_zero() {
            thread::sleep(self.delay);
        }
    }

    fn replace(&self, backspaces: usize, text: &str, fix_autocomplete: bool) {
        let mut backspaces = backspaces;
        // Address bars keep an inline suggestion selected that the first Backspace would
        // delete instead of the letter: a space replaces it, one more Backspace removes it.
        if fix_autocomplete && backspaces > 0 {
            self.tap_key(SPACE);
            backspaces += 1;
        }
        for _ in 0..backspaces {
            self.tap_key(vk::DELETE);
        }
        self.type_text(text);
    }
}

/// A running tap. Dropping it stops key interception.
pub struct Tap {
    tap: CGEventTap<'static>,
    disabled: Arc<AtomicBool>,
}

impl Tap {
    /// macOS switches off a tap that stalls; call this regularly to switch it back on.
    pub fn keep_alive(&self) {
        if self.disabled.swap(false, Ordering::SeqCst) {
            eprintln!("[unikey-macos] Event tap was disabled by the system; re-enabling");
            self.tap.enable();
        }
    }
}

/// Install the tap on the current thread's run loop. `on_toggle` runs after the hotkey
/// flips Vietnamese on or off.
pub fn install(state: Arc<Mutex<State>>, on_toggle: impl Fn() + Send + 'static) -> Result<Tap> {
    let disabled = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&disabled);

    let callback = move |_proxy, etype: CGEventType, event: &CGEvent| {
        match etype {
            CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                flag.store(true, Ordering::SeqCst);
                return CallbackResult::Keep;
            }
            CGEventType::LeftMouseDown
            | CGEventType::RightMouseDown
            | CGEventType::OtherMouseDown => {
                if let Ok(mut s) = state.lock() {
                    s.handler.reset();
                }
                return CallbackResult::Keep;
            }
            CGEventType::KeyDown | CGEventType::KeyUp => {}
            _ => return CallbackResult::Keep,
        }
        if event.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA) == OWN_EVENT {
            return CallbackResult::Keep;
        }

        let flags = event.get_flags();
        let key = KeyEvent {
            keycode: event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16,
            down: matches!(etype, CGEventType::KeyDown),
            autorepeat: event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) != 0,
            shift: flags.contains(CGEventFlags::CGEventFlagShift),
            caps_lock: flags.contains(CGEventFlags::CGEventFlagAlphaShift),
            ctrl: flags.contains(CGEventFlags::CGEventFlagControl),
            alt: flags.contains(CGEventFlags::CGEventFlagAlternate),
            cmd: flags.contains(CGEventFlags::CGEventFlagCommand),
        };

        let Ok(mut s) = state.lock() else {
            return CallbackResult::Keep;
        };
        match s.handler.handle(key) {
            Action::Pass => CallbackResult::Keep,
            Action::Swallow => CallbackResult::Drop,
            Action::Toggle => {
                let on = s.toggle();
                let status = if on {
                    format!("BẬT Tiếng Việt ({:?})", s.cfg.input_method)
                } else {
                    "TẮT Tiếng Việt (English)".to_string()
                };
                eprintln!("[unikey-macos] {status}");
                notify(s.cfg.notify_on_toggle, &status);
                drop(s);
                on_toggle();
                CallbackResult::Drop
            }
            Action::Replace { backspaces, text } => match Poster::new(s.cfg.key_delay_us) {
                Some(poster) => {
                    poster.replace(backspaces, &text, s.cfg.fix_autocomplete);
                    CallbackResult::Drop
                }
                // Cannot type the replacement: keep the raw key rather than lose it.
                None => {
                    s.handler.reset();
                    CallbackResult::Keep
                }
            },
        }
    };

    let tap = CGEventTap::new(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        vec![
            CGEventType::KeyDown,
            CGEventType::KeyUp,
            CGEventType::LeftMouseDown,
            CGEventType::RightMouseDown,
            CGEventType::OtherMouseDown,
        ],
        callback,
    )
    .map_err(|()| anyhow!(PERMISSION_HELP))?;

    let source = tap
        .mach_port()
        .create_runloop_source(0)
        .map_err(|()| anyhow!("Không tạo được run loop source cho event tap"))?;
    // SAFETY: reading a Core Foundation constant mode string.
    CFRunLoop::get_current().add_source(&source, unsafe { kCFRunLoopCommonModes });
    tap.enable();
    Ok(Tap { tap, disabled })
}
