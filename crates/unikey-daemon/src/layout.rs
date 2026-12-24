// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Is the `unikeyvn` layout really active? Typing Vietnamese on any other layout
//! produces wrong letters, so the daemon passes keys through until it is.

use std::fs::File;
use std::os::unix::fs::FileExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use wayland_client::protocol::{wl_keyboard, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum};

#[derive(Default)]
struct Probe {
    seat: Option<wl_seat::WlSeat>,
    keymap: Option<String>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for Probe {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global { name, interface, .. } = event {
            if interface == "wl_seat" && state.seat.is_none() {
                state.seat = Some(registry.bind(name, 1, qh, ()));
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for Probe {
    fn event(
        _: &mut Self,
        seat: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(caps),
        } = event
        {
            if caps.contains(wl_seat::Capability::Keyboard) {
                seat.get_keyboard(qh, ());
            }
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for Probe {
    fn event(
        state: &mut Self,
        _: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Keymap { fd, size, .. } = event {
            let mut bytes = vec![0; size as usize];
            if File::from(fd).read_exact_at(&mut bytes, 0).is_ok() {
                state.keymap = Some(String::from_utf8_lossy(&bytes).into_owned());
            }
        }
    }
}

/// The compositor's current keymap, or `None` if it cannot be asked.
fn compositor_keymap() -> Option<String> {
    let conn = Connection::connect_to_env().ok()?;
    let mut queue = conn.new_event_queue();
    conn.display().get_registry(&queue.handle(), ());
    let mut probe = Probe::default();
    // Globals, then seat capabilities, then the keymap.
    for _ in 0..3 {
        queue.roundtrip(&mut probe).ok()?;
    }
    probe.keymap
}

fn gsettings(key: &str) -> Option<String> {
    let out = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.input-sources", key])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// GNOME lists the active input source first in `mru-sources` (empty until first switch).
fn first_source_is_unikeyvn(mru: &str, sources: &str) -> bool {
    // An empty list prints as `@a(ss) []`.
    let list = if mru.contains("('") { mru } else { sources };
    list.trim_start().starts_with("[('xkb', 'unikeyvn")
}

/// Does the keymap contain `ạ`? Serializers write its keysym as a number, a name or `Uxxxx`.
fn has_vietnamese(keymap: &str) -> bool {
    ["0x1001ea1", "abelowdot", "U1EA1"]
        .iter()
        .any(|sym| keymap.contains(sym))
}

/// `None` when this cannot be determined.
fn probe() -> Option<bool> {
    let keymap = compositor_keymap()?;
    let selected = first_source_is_unikeyvn(&gsettings("mru-sources")?, &gsettings("sources")?);
    Some(has_vietnamese(&keymap) && selected)
}

/// Explain what the layout check sees (`--check-layout`).
pub fn report() {
    let keymap = compositor_keymap();
    println!("keymap bytes: {:?}", keymap.as_ref().map(String::len));
    println!("Vietnamese letters loaded: {:?}", keymap.as_deref().map(has_vietnamese));
    println!("mru-sources: {:?}", gsettings("mru-sources"));
    println!("sources: {:?}", gsettings("sources"));
    println!("ready: {:?}", probe());
}

/// Keep `ready` up to date in the background. An unknown state leaves it unchanged.
pub fn watch(ready: Arc<AtomicBool>) {
    thread::spawn(move || loop {
        if let Some(now) = probe() {
            ready.store(now, Ordering::SeqCst);
        }
        thread::sleep(Duration::from_secs(3));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keymap_detection() {
        // As serialized by GNOME 50.
        assert!(has_vietnamese("symbols[1]= [ 0x1001ea1, 0x1001ea0 ]"));
        assert!(!has_vietnamese("symbols[1]= [ 0x61, 0x41 ]"));
    }

    #[test]
    fn active_source() {
        let vn = "[('xkb', 'unikeyvn'), ('xkb', 'us')]";
        let us = "[('xkb', 'us'), ('xkb', 'unikeyvn')]";
        assert!(first_source_is_unikeyvn(vn, us));
        assert!(!first_source_is_unikeyvn(us, vn));
        assert!(first_source_is_unikeyvn("@a(ss) []", vn));
    }
}
