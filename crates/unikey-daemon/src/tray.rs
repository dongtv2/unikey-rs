// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Top-bar V/E indicator (StatusNotifierItem; on GNOME via the AppIndicator extension).

use unikey_platform::config::InputMethodArg;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem, SubMenu};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Menu entries of the input method radio group, in order.
const METHODS: [(InputMethodArg, &str); 2] =
    [(InputMethodArg::Telex, "Telex"), (InputMethodArg::Vni, "VNI")];
const HOMEPAGE: &str = "https://github.com/dongtv2/unikey-rs";
const ISSUES: &str = "https://github.com/dongtv2/unikey-rs/issues";
const EMAIL: &str = "thanvandong@gmail.com";

/// Choices made in the menu, applied by the keyboard loop (which owns the engine).
#[derive(Default)]
pub struct Requests {
    pub toggle: AtomicBool,
    pub input_method: Mutex<Option<InputMethodArg>>,
    pub modern_tone: Mutex<Option<bool>>,
}

pub struct Indicator {
    enabled: bool,
    input_method: InputMethodArg,
    modern_tone: bool,
    requests: Arc<Requests>,
}

impl Indicator {
    fn request_toggle(&mut self) {
        self.requests.toggle.store(true, Ordering::SeqCst);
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

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            CheckmarkItem {
                label: "Tiếng Việt (Super+Space)".into(),
                checked: self.enabled,
                activate: Box::new(Self::request_toggle),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            RadioGroup {
                // Out of range (nothing marked) for the SimpleTelex variants set in the file.
                selected: METHODS
                    .iter()
                    .position(|(m, _)| *m == self.input_method)
                    .unwrap_or(METHODS.len()),
                select: Box::new(|tray: &mut Self, index| {
                    if let Some((method, _)) = METHODS.get(index) {
                        tray.input_method = *method;
                        if let Ok(mut request) = tray.requests.input_method.lock() {
                            *request = Some(*method);
                        }
                    }
                }),
                options: METHODS
                    .iter()
                    .map(|(_, label)| RadioItem {
                        label: (*label).into(),
                        ..Default::default()
                    })
                    .collect(),
            }
            .into(),
            MenuItem::Separator,
            CheckmarkItem {
                label: "Đặt dấu kiểu mới (hoà, thuỷ)".into(),
                checked: self.modern_tone,
                activate: Box::new(|tray: &mut Self| {
                    tray.modern_tone = !tray.modern_tone;
                    if let Ok(mut request) = tray.requests.modern_tone.lock() {
                        *request = Some(tray.modern_tone);
                    }
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            SubMenu {
                label: "Giới thiệu".into(),
                submenu: vec![
                    info(concat!("Unikey-RS ", env!("CARGO_PKG_VERSION"))),
                    info("Giấy phép GPL-3.0-or-later"),
                    info("Lõi chuyển từ ukengine (Phạm Kim Long)"),
                    link("Mã nguồn", HOMEPAGE.into()),
                    link("Báo lỗi trên GitHub", ISSUES.into()),
                    link(&format!("Email: {EMAIL}"), format!("mailto:{EMAIL}")),
                ],
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// A greyed-out line of text.
fn info(text: &str) -> MenuItem<Indicator> {
    StandardItem {
        label: text.into(),
        enabled: false,
        ..Default::default()
    }
    .into()
}

/// A menu line that opens `url` with the desktop's default application.
fn link(label: &str, url: String) -> MenuItem<Indicator> {
    StandardItem {
        label: label.into(),
        activate: Box::new(move |_| open(&url)),
        ..Default::default()
    }
    .into()
}

fn open(url: &str) {
    match Command::new("xdg-open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        // Reap the child without blocking the menu.
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(e) => eprintln!("[unikey-daemon] Cannot open {url}: {e}"),
    }
}

/// Show the indicator. Typing keeps working without it, so failure is only logged.
pub fn spawn(
    enabled: bool,
    input_method: InputMethodArg,
    modern_tone: bool,
    requests: Arc<Requests>,
) -> Option<Handle<Indicator>> {
    Indicator {
        enabled,
        input_method,
        modern_tone,
        requests,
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
