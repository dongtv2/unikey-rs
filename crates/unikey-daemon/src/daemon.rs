// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Multi-keyboard `evdev` capture loop, `Ctrl+Alt+Z` toggle, and clean ungrab on exit.

use unikey_platform::config::AppConfig;
use crate::emitter::{Emitter, VIRTUAL_DEVICE_NAME, VIRTUAL_PRODUCT_ID, VIRTUAL_VENDOR_ID};
use crate::layout;
use crate::keymap::{is_word_reset_key, keycode_to_ascii, ModifierState};
use crate::tray;
use anyhow::{Context, Result};
use evdev::{Device, EventSummary, KeyCode, LedCode};
use nix::poll::{poll, PollFd, PollFlags, PollTimeout};
use std::collections::HashSet;
use std::os::fd::AsFd;
use std::time::Instant;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use unikey_core::Engine;

pub fn is_physical_keyboard(dev: &Device) -> bool {
    let name = dev.name().unwrap_or("");
    if name == VIRTUAL_DEVICE_NAME {
        return false;
    }
    let id = dev.input_id();
    if id.vendor() == VIRTUAL_VENDOR_ID && id.product() == VIRTUAL_PRODUCT_ID {
        return false;
    }
    let Some(keys) = dev.supported_keys() else {
        return false;
    };
    keys.contains(KeyCode::KEY_A)
        && keys.contains(KeyCode::KEY_Z)
        && keys.contains(KeyCode::KEY_SPACE)
        && keys.contains(KeyCode::KEY_ENTER)
}

pub fn discover_keyboards() -> Vec<(PathBuf, Device)> {
    evdev::enumerate()
        .filter(|(_, dev)| is_physical_keyboard(dev))
        .collect()
}

pub fn list_keyboards() {
    let kbs = discover_keyboards();
    if kbs.is_empty() {
        println!("No readable physical keyboards found in /dev/input/event*.");
        println!("Check that your user belongs to the `input` group (and re-login if just added).");
        return;
    }
    println!("Detected physical keyboards:");
    for (path, dev) in kbs {
        println!(
            "  {}  |  {}",
            path.display(),
            dev.name().unwrap_or("<unnamed>")
        );
    }
}

fn send_notification(enabled: bool, title: &str, body: &str) {
    if !enabled {
        return;
    }
    let _ = Command::new("notify-send")
        .args(["-a", "unikey-rs", "-t", "1400", title, body])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Flip Vietnamese on/off and tell the user.
fn toggle(engine: &mut Engine, cfg: &AppConfig) -> bool {
    let now_on = engine.toggle_enabled();
    let status = if now_on {
        format!("BẬT Tiếng Việt ({:?})", cfg.input_method)
    } else {
        "TẮT Tiếng Việt (English)".to_string()
    };
    eprintln!("[unikey-daemon] {status}");
    send_notification(cfg.notify_on_toggle, "Unikey-RS", &status);
    now_on
}

/// Grabbed keyboards plus watched (never grabbed) mice/touchpads, updated on hotplug.
#[derive(Default)]
struct Devices {
    keyboards: Vec<(PathBuf, Device)>,
    pointers: Vec<(PathBuf, Device)>,
    /// Event nodes already examined, so each is opened only once.
    seen: HashSet<PathBuf>,
}

fn is_pointer(dev: &Device) -> bool {
    dev.supported_keys()
        .is_some_and(|k| k.contains(KeyCode::BTN_LEFT) || k.contains(KeyCode::BTN_TOUCH))
}

fn caps_lock_on(dev: &Device) -> bool {
    dev.get_led_state()
        .is_ok_and(|leds| leds.contains(LedCode::LED_CAPSL))
}

impl Devices {
    /// Open event nodes that appeared since the last call. Returns true if a
    /// newly grabbed keyboard reports CapsLock on.
    fn scan(&mut self) -> bool {
        let mut caps = false;
        let Ok(entries) = std::fs::read_dir("/dev/input") else {
            return false;
        };
        let present: HashSet<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("event"))
            })
            .collect();
        self.seen.retain(|p| present.contains(p));
        for path in present {
            if self.seen.contains(&path) {
                continue;
            }
            // A failed open (permissions not applied yet) is retried next scan.
            let Ok(mut dev) = Device::open(&path) else {
                continue;
            };
            let keyboard = is_physical_keyboard(&dev);
            if !keyboard && !is_pointer(&dev) {
                self.seen.insert(path);
                continue;
            }
            if let Err(e) = dev.set_nonblocking(true) {
                eprintln!("[unikey-daemon] Cannot use {}: {e}", path.display());
                continue;
            }
            if keyboard {
                if let Err(e) = dev.grab() {
                    eprintln!("[unikey-daemon] Cannot grab {}: {e}", path.display());
                    continue;
                }
                caps |= caps_lock_on(&dev);
                eprintln!(
                    "[unikey-daemon] Grabbed keyboard: {} ({})",
                    dev.name().unwrap_or("<unnamed>"),
                    path.display()
                );
                self.keyboards.push((path.clone(), dev));
            } else {
                self.pointers.push((path.clone(), dev));
            }
            self.seen.insert(path);
        }
        caps
    }

    /// Sleep until any device has input, at most `timeout_ms`.
    fn wait(&self, timeout_ms: u16) {
        let mut fds: Vec<PollFd> = self
            .keyboards
            .iter()
            .chain(&self.pointers)
            .map(|(_, d)| PollFd::new(d.as_fd(), PollFlags::POLLIN))
            .collect();
        // An interrupted poll (signal) is fine: the loop re-checks its flags.
        let _ = poll(&mut fds, PollTimeout::from(timeout_ms));
    }

    /// Drain pointer events; true if any button or touch was pressed.
    fn pointer_pressed(&mut self) -> bool {
        let mut pressed = false;
        self.pointers.retain_mut(|(_, dev)| match dev.fetch_events() {
            Ok(events) => {
                for ev in events {
                    if let EventSummary::Key(_, key, 1) = ev.destructure() {
                        pressed |= matches!(
                            key,
                            KeyCode::BTN_LEFT
                                | KeyCode::BTN_RIGHT
                                | KeyCode::BTN_MIDDLE
                                | KeyCode::BTN_TOUCH
                        );
                    }
                }
                true
            }
            Err(e) => e.kind() == std::io::ErrorKind::WouldBlock,
        });
        pressed
    }
}

impl Drop for Devices {
    fn drop(&mut self) {
        for (path, dev) in &mut self.keyboards {
            let _ = dev.ungrab();
            eprintln!("[unikey-daemon] Released keyboard: {}", path.display());
        }
    }
}

pub fn run(mut cfg: AppConfig) -> Result<()> {
    if discover_keyboards().is_empty() {
        eprintln!(
            "[unikey-daemon] No readable keyboard yet; waiting. If this persists, add your \
             user to the `input` group and log in again."
        );
    }

    let running = Arc::new(AtomicBool::new(true));
    {
        let running_flag = Arc::clone(&running);
        ctrlc::set_handler(move || {
            running_flag.store(false, Ordering::SeqCst);
        })
        .context("Failed to install SIGINT/SIGTERM handler")?;
    }

    // Brief settle delay before grabbing so any Enter key used to start the daemon is released
    thread::sleep(Duration::from_millis(180));

    let mut emitter = Emitter::new(cfg.key_delay_us, cfg.fix_autocomplete)?;

    let mut engine = Engine::new(cfg.engine_options());
    engine.set_enabled(cfg.start_enabled);
    let mut mods = ModifierState::default();
    let mut devices = Devices::default();
    mods.caps_lock = devices.scan();
    let mut last_scan = Instant::now();
    let layout_ready = Arc::new(AtomicBool::new(true));
    layout::watch(Arc::clone(&layout_ready));
    let mut was_ready = true;
    let requests = Arc::new(tray::Requests::default());
    let indicator = tray::spawn(
        engine.is_enabled(),
        cfg.input_method,
        cfg.modern_tone,
        Arc::clone(&requests),
    );

    eprintln!(
        "[unikey-daemon] Running | IM={:?} | Enabled={} | Toggle=Super+Space,Ctrl+Alt+Z",
        cfg.input_method,
        engine.is_enabled()
    );

    while running.load(Ordering::SeqCst) {
        devices.wait(250);
        if last_scan.elapsed() >= Duration::from_secs(1) {
            last_scan = Instant::now();
            if devices.scan() {
                mods.caps_lock = true;
            }
        }

        let ready = layout_ready.load(Ordering::SeqCst);
        if ready != was_ready {
            was_ready = ready;
            engine.reset();
            tray::set_enabled(&indicator, ready && engine.is_enabled());
            if !ready {
                let msg = "Bảng phím unikeyvn chưa được chọn hoặc chưa nạp: tạm tắt tiếng Việt";
                eprintln!("[unikey-daemon] {msg}");
                send_notification(cfg.notify_on_toggle, "Unikey-RS", msg);
            }
        }

        let chosen = requests.input_method.lock().ok().and_then(|mut r| r.take());
        if let Some(method) = chosen {
            cfg.input_method = method;
            engine.set_options(cfg.engine_options());
            engine.reset();
            eprintln!("[unikey-daemon] Input method: {method:?}");
            if let Err(e) = cfg.save_input_method() {
                eprintln!("[unikey-daemon] Choice not saved: {e:#}");
            }
        }

        let tone = requests.modern_tone.lock().ok().and_then(|mut r| r.take());
        if let Some(modern) = tone {
            cfg.modern_tone = modern;
            engine.set_options(cfg.engine_options());
            engine.reset();
            eprintln!("[unikey-daemon] Modern tone placement: {modern}");
            if let Err(e) = cfg.save_modern_tone() {
                eprintln!("[unikey-daemon] Choice not saved: {e:#}");
            }
        }

        if requests.toggle.swap(false, Ordering::SeqCst) {
            let now_on = toggle(&mut engine, &cfg);
            tray::set_enabled(&indicator, ready && now_on);
        }

        // A click may move the caret; never backspace into unrelated text.
        if devices.pointer_pressed() {
            engine.reset();
        }

        let mut lost = Vec::new();
        for (path, dev) in &mut devices.keyboards {
            match dev.fetch_events() {
                Ok(iter) => {
                    for ev in iter {
                        match ev.destructure() {
                            EventSummary::Key(_, key, value) => {
                                // Track modifiers and always pass modifier events through
                                if mods.update(key, value) {
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Toggle Vietnamese ON/OFF on Ctrl+Alt+Z (press)
                                if value == 1
                                    && key == KeyCode::KEY_Z
                                    && mods.ctrl()
                                    && mods.alt()
                                    && !mods.meta()
                                    && !mods.shift()
                                {
                                    let now_on = toggle(&mut engine, &cfg);
                                    tray::set_enabled(&indicator, ready && now_on);
                                    continue;
                                }

                                // Super+Space also toggles. The key is still forwarded: GNOME's
                                // own input-source shortcut absorbs it, so releasing Super does
                                // not open the Activities overview.
                                if value == 1
                                    && key == KeyCode::KEY_SPACE
                                    && mods.meta()
                                    && !mods.ctrl()
                                    && !mods.alt()
                                    && !mods.shift()
                                {
                                    let now_on = toggle(&mut engine, &cfg);
                                    tray::set_enabled(&indicator, ready && now_on);
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Swallow the release of the consumed Z while Ctrl+Alt are still held
                                if value == 0
                                    && key == KeyCode::KEY_Z
                                    && mods.ctrl()
                                    && mods.alt()
                                    && !mods.meta()
                                {
                                    continue;
                                }

                                // Pass through key releases directly unless it's a swallowed shortcut
                                if value == 0 {
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Any Ctrl / Alt / Super combo resets buffer and passes straight through
                                if mods.has_command_modifier() {
                                    engine.reset();
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Navigation / Enter / Tab / Esc resets word buffer and passes through
                                if is_word_reset_key(key) {
                                    engine.reset();
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Autorepeat is generated by the compositor/app itself (libinput
                                // ignores value 2), so the engine cannot know how many characters
                                // appeared: end the word instead of guessing.
                                if value == 2 {
                                    engine.reset();
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Wrong layout: behave like a plain keyboard.
                                if !ready {
                                    engine.reset();
                                    emitter.forward_event(ev)?;
                                    continue;
                                }

                                // Backspace processing (tone repositioning on vowel deletion)
                                if key == KeyCode::KEY_BACKSPACE {
                                    let res = engine.process_backspace();
                                    if res.consumed {
                                        emitter.emit_replacement(
                                            res.backspaces,
                                            &res.text,
                                            &mods,
                                        )?;
                                    } else {
                                        emitter.forward_event(ev)?;
                                    }
                                    continue;
                                }

                                // Printable ASCII keys -> feed to unikey-core
                                if engine.is_enabled() {
                                    if let Some(ch) =
                                        keycode_to_ascii(key, mods.shift(), mods.caps_lock)
                                    {
                                        let res = engine.process_char(ch);
                                        if res.consumed {
                                            emitter.emit_replacement(
                                                res.backspaces,
                                                &res.text,
                                                &mods,
                                            )?;
                                            continue;
                                        }
                                    }
                                }

                                emitter.forward_event(ev)?;
                            }
                            _ => {
                                // Forward SYN and non-key events untouched
                                emitter.forward_event(ev)?;
                            }
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => {
                    eprintln!("[unikey-daemon] Lost keyboard {}: {e}", path.display());
                    lost.push(path.clone());
                }
            }
        }

        if !lost.is_empty() {
            devices.keyboards.retain(|(p, _)| !lost.contains(p));
            for path in &lost {
                devices.seen.remove(path);
            }
            // Its key releases will never arrive.
            emitter.release_all()?;
            mods = ModifierState {
                caps_lock: mods.caps_lock,
                ..Default::default()
            };
            engine.reset();
        }
    }

    eprintln!("[unikey-daemon] Shutting down cleanly.");
    Ok(())
}
