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
    CGEventTapProxy, CGEventType, CallbackResult, EventField,
};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use foreign_types::ForeignType;
use objc2_app_kit::NSWorkspace;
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

/// Apps whose address or search bar selects an inline suggestion that the first Backspace
/// would delete instead of the letter.
const BROWSERS: &[&str] = &[
    "com.apple.Safari",
    "com.google.Chrome",
    "com.google.Chrome.canary",
    "com.microsoft.edgemac",
    "com.brave.Browser",
    "com.vivaldi.Vivaldi",
    "com.operasoftware.Opera",
    "org.mozilla.firefox",
    "company.thebrowser.Browser",
    "app.zen-browser.zen",
];

fn is_browser(bundle_id: &str) -> bool {
    BROWSERS.contains(&bundle_id)
}

fn frontmost_bundle_id() -> Option<String> {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .and_then(|app| app.bundleIdentifier())
        .map(|id| id.to_string())
}

fn frontmost_is_browser() -> bool {
    frontmost_bundle_id().is_some_and(|id| is_browser(&id))
}

/// True while the user is in System Settings or its authentication prompt. Asking for permission then makes macOS
/// reset the grant the user is in the middle of choosing.
pub fn settings_is_frontmost() -> bool {
    // System Settings, and the password / Touch ID prompt it raises.
    frontmost_bundle_id().is_some_and(|id| {
        matches!(
            id.as_str(),
            "com.apple.systempreferences"
                | "com.apple.SecurityAgent"
                | "com.apple.LocalAuthentication.UIAgent"
                | "com.apple.accessibility.universalAccessAuthWarn"
        )
    })
}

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

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    /// Insert an event into the stream right after this tap, ahead of any key press that is
    /// already queued behind the one being handled.
    fn CGEventTapPostEvent(proxy: CGEventTapProxy, event: core_graphics::sys::CGEventRef);
}

/// How replacement events enter the system. `UNIKEY_POST=proxy|hid|mixed` overrides the
/// default, for apps (some WebKit terminals) that drop text typed through the tap proxy.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PostMode {
    /// Right after our tap, ahead of queued key presses (keeps order when typing fast).
    Proxy,
    /// At the start of the HID stream, like a physical keyboard.
    Hid,
    /// Backspaces through the proxy, text through the HID stream.
    Mixed,
}

impl PostMode {
    fn from_env() -> Self {
        match std::env::var("UNIKEY_POST").as_deref() {
            Ok("hid") => Self::Hid,
            Ok("mixed") => Self::Mixed,
            _ => Self::Proxy,
        }
    }
}

struct Poster {
    mode: PostMode,
    /// Pause after the replacement, while the tap still holds back the next key press, so a
    /// slow app has applied our events before the user's next letter reaches it.
    settle: Duration,
    proxy: CGEventTapProxy,
    source: CGEventSource,
    delay: Duration,
}

impl Poster {
    fn new(proxy: CGEventTapProxy, delay_us: u64) -> Option<Self> {
        Some(Self {
            mode: PostMode::from_env(),
            settle: Duration::from_micros(
                std::env::var("UNIKEY_SETTLE_US")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| (delay_us * 4).max(6000)),
            ),
            proxy,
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
        let via_hid = match self.mode {
            PostMode::Proxy => false,
            PostMode::Hid => true,
            PostMode::Mixed => text.is_some(),
        };
        if via_hid {
            ev.post(CGEventTapLocation::HID);
        } else {
            // SAFETY: `proxy` is the live proxy of the tap callback we are running in, and
            // the event is a valid CGEvent we own.
            unsafe { CGEventTapPostEvent(self.proxy, ev.as_ptr()) };
        }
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
        thread::sleep(self.settle);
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

    let callback = move |proxy: CGEventTapProxy, etype: CGEventType, event: &CGEvent| {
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
            Action::Replace { backspaces, text } => match Poster::new(proxy, s.cfg.key_delay_us) {
                Some(poster) => {
                    // The space-and-extra-Backspace trick races in terminals and Electron apps and
                    // eats letters there, so it is for browsers only.
                    let fix = s.cfg.fix_autocomplete && frontmost_is_browser();
                    poster.replace(backspaces, &text, fix);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_browsers_get_the_autocomplete_fix() {
        assert!(is_browser("com.google.Chrome"));
        assert!(is_browser("com.apple.Safari"));
        assert!(!is_browser("com.apple.Terminal"));
        assert!(!is_browser("com.dongthan.mettanote"));
    }
}
