// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Top-bar V/E indicator (StatusNotifierItem; on GNOME via the AppIndicator extension).

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::CheckmarkItem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct Indicator {
    enabled: bool,
    /// Set by a click; the keyboard loop owns the engine and performs the toggle.
    toggle_requested: Arc<AtomicBool>,
}

impl Indicator {
    fn request_toggle(&mut self) {
        self.toggle_requested.store(true, Ordering::SeqCst);
    }
}

/// White V (on red) or E (on grey), as ARGB32 pixels.
fn icon(enabled: bool) -> ksni::Icon {
    const SIZE: usize = 32;
    const SCALE: usize = 4;
    let (glyph, background) = if enabled {
        (
            ["10001", "10001", "10001", "10001", "10001", "01010", "00100"],
            [255, 200, 30, 40],
        )
    } else {
        (
            ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
            [255, 90, 90, 90],
        )
    };
    let (left, top) = ((SIZE - 5 * SCALE) / 2, (SIZE - 7 * SCALE) / 2);
    let mut data = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let lit = x >= left
                && y >= top
                && glyph
                    .get((y - top) / SCALE)
                    .and_then(|row| row.as_bytes().get((x - left) / SCALE))
                    == Some(&b'1');
            data.extend(if lit { [255; 4] } else { background });
        }
    }
    ksni::Icon {
        width: SIZE as i32,
        height: SIZE as i32,
        data,
    }
}

impl ksni::Tray for Indicator {
    fn id(&self) -> String {
        "unikey-rs".into()
    }

    fn title(&self) -> String {
        if self.enabled {
            "Unikey-RS: Tiếng Việt".into()
        } else {
            "Unikey-RS: English".into()
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![icon(self.enabled)]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.request_toggle();
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![CheckmarkItem {
            label: "Tiếng Việt (Super+Space)".into(),
            checked: self.enabled,
            activate: Box::new(Self::request_toggle),
            ..Default::default()
        }
        .into()]
    }
}

/// Show the indicator. Typing keeps working without it, so failure is only logged.
pub fn spawn(enabled: bool, toggle_requested: Arc<AtomicBool>) -> Option<Handle<Indicator>> {
    Indicator {
        enabled,
        toggle_requested,
    }
    // The daemon may start before GNOME Shell's tray host is ready.
    .assume_sni_available(true)
    .spawn()
    .map_err(|e| eprintln!("[unikey-daemon] No tray indicator: {e}"))
    .ok()
}

pub fn set_enabled(handle: &Option<Handle<Indicator>>, enabled: bool) {
    if let Some(handle) = handle {
        handle.update(|t| t.enabled = enabled);
    }
}
