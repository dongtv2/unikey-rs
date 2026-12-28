// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Menu bar app: owns the event loop, the status item and the key tap.

use crate::permissions::Permissions;
use crate::{launchagent, state::State, tap};
use anyhow::{Context, Result};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{TrayIcon, TrayIconBuilder};
use unikey_platform::config::{AppConfig, InputMethodArg};

enum UserEvent {
    Menu(MenuEvent),
    Refresh,
}

struct Ui {
    tray: TrayIcon,
    toggle: CheckMenuItem,
    telex: CheckMenuItem,
    vni: CheckMenuItem,
    modern: CheckMenuItem,
    autostart: CheckMenuItem,
    permission: MenuItem,
    quit: MenuItem,
}

impl Ui {
    fn new(state: &State, has_tap: bool, perms: Permissions) -> Result<Self> {
        let toggle = CheckMenuItem::new("Gõ tiếng Việt  (⌃⌥Z)", true, false, None);
        let telex = CheckMenuItem::new("Telex", true, false, None);
        let vni = CheckMenuItem::new("VNI", true, false, None);
        let method = Submenu::with_items("Kiểu gõ", true, &[&telex, &vni])?;
        let modern = CheckMenuItem::new("Đặt dấu kiểu mới (hoà, thuỷ)", true, false, None);
        let autostart = CheckMenuItem::new("Khởi động cùng macOS", true, false, None);
        let permission = MenuItem::new("", true, None);
        let quit = MenuItem::new("Thoát Unikey-RS", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &permission,
            &toggle,
            &method,
            &modern,
            &PredefinedMenuItem::separator(),
            &autostart,
            &PredefinedMenuItem::separator(),
            &quit,
        ])?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_title(state.title())
            .with_tooltip("Unikey-RS")
            .build()
            .context("Không tạo được biểu tượng trên thanh menu")?;

        let ui = Self {
            tray,
            toggle,
            telex,
            vni,
            modern,
            autostart,
            permission,
            quit,
        };
        ui.refresh(state, has_tap, perms);
        Ok(ui)
    }

    fn refresh(&self, state: &State, has_tap: bool, _perms: Permissions) {
        self.tray
            .set_title(Some(if has_tap { state.title() } else { "⚠︎" }));
        self.permission.set_text(if has_tap {
            "Đã cấp quyền bàn phím ✓".to_string()
        } else {
            "⚠︎ Chưa có quyền điều khiển máy — bấm để cấp…".to_string()
        });
        self.permission.set_enabled(!has_tap);
        self.toggle.set_checked(state.handler.is_enabled());
        let method = state.cfg.input_method;
        self.telex.set_checked(method == InputMethodArg::Telex);
        self.vni.set_checked(method == InputMethodArg::Vni);
        self.modern.set_checked(state.cfg.modern_tone);
        self.autostart.set_checked(launchagent::is_installed());
    }

    fn on_menu(
        &self,
        id: &tray_icon::menu::MenuId,
        state: &mut State,
        has_tap: bool,
        perms: Permissions,
    ) -> bool {
        if id == self.permission.id() {
            open_privacy_settings();
        } else if id == self.toggle.id() {
            state.toggle();
        } else if id == self.telex.id() {
            state.set_input_method(InputMethodArg::Telex);
        } else if id == self.vni.id() {
            state.set_input_method(InputMethodArg::Vni);
        } else if id == self.modern.id() {
            let modern = !state.cfg.modern_tone;
            state.set_modern_tone(modern);
        } else if id == self.autostart.id() {
            let result = if launchagent::is_installed() {
                launchagent::uninstall()
            } else {
                launchagent::install().map(|_| ())
            };
            if let Err(e) = result {
                eprintln!("[unikey-macos] Launch agent: {e:#}");
            }
        } else if id == self.quit.id() {
            return false;
        }
        self.refresh(state, has_tap, perms);
        true
    }
}

/// Start a fresh copy of this app a moment from now, after this one has exited.
fn relaunch() {
    eprintln!("[unikey-macos] Relaunching to pick up the new permission");
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    // Inside Unikey-RS.app/Contents/MacOS: reopen the bundle, otherwise the bare binary.
    let bundle = exe
        .ancestors()
        .nth(3)
        .filter(|p| p.extension().is_some_and(|e| e == "app"));
    let script = match bundle {
        Some(_) => r#"sleep 1.5; exec open -n "$1" --args --relaunched"#,
        None => r#"sleep 1.5; exec "$1" --relaunched"#,
    };
    let target = bundle.unwrap_or(&exe);
    let _ = Command::new("sh")
        .args(["-c", script, "sh"])
        .arg(target)
        .spawn();
}

fn open_privacy_settings() {
    for pane in ["Privacy_ListenEvent", "Privacy_Accessibility"] {
        let _ = Command::new("open")
            .arg(format!(
                "x-apple.systempreferences:com.apple.preference.security?{pane}"
            ))
            .status();
    }
}

pub fn run(cfg: AppConfig, relaunched: bool) -> Result<()> {
    let state = Arc::new(Mutex::new(State::new(cfg)));

    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    // Menu bar only: no Dock icon.
    event_loop.set_activation_policy(ActivationPolicy::Accessory);
    let proxy = event_loop.create_proxy();

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = menu_proxy.send_event(UserEvent::Menu(e));
    }));

    let hotkey_proxy = proxy.clone();
    let install = move |state: &Arc<Mutex<State>>| {
        let proxy = hotkey_proxy.clone();
        tap::install(Arc::clone(state), move || {
            let _ = proxy.send_event(UserEvent::Refresh);
        })
    };

    // Without permission there is no tap yet: show the icon anyway. macOS often applies a
    // new permission only to processes started afterwards, so once it is granted the app
    // starts a fresh copy of itself.
    let mut perms = Permissions::check();
    if !perms.all() {
        perms.request();
    }
    // Never gate on the preflight answers: macOS 27 grants tap access without Input
    // Monitoring, so they can say "no" while creating the tap works.
    let mut tap = match install(&state) {
        Ok(t) => Some(t),
        Err(e) => {
            eprintln!(
                "[unikey-macos] {e:#} (accessibility={}, input_monitoring={})",
                perms.accessibility, perms.input_monitoring
            );
            None
        }
    };
    eprintln!("[unikey-macos] Running | Toggle=Ctrl+Option+Z");

    let mut ui: Option<Ui> = None;
    let mut last_try = Instant::now();
    let can_relaunch = !relaunched;
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(500));
        match &tap {
            Some(t) => t.keep_alive(),
            // Stay quiet while the user is choosing in System Settings: every access request
            // makes macOS reset the grant being chosen.
            None if last_try.elapsed() >= Duration::from_secs(5)
                && !tap::settings_is_frontmost() =>
            {
                last_try = Instant::now();
                let now = Permissions::check();
                if now != perms {
                    if let (Some(ui), Ok(s)) = (&ui, state.lock()) {
                        ui.refresh(&s, false, now);
                    }
                }
                if now.missing_count() < perms.missing_count() && can_relaunch {
                    // Something was just granted.
                    relaunch();
                    *flow = ControlFlow::Exit;
                    return;
                }
                perms = now;
                if let Ok(t) = install(&state) {
                    eprintln!("[unikey-macos] Key tap installed");
                    tap = Some(t);
                    if let (Some(ui), Ok(s)) = (&ui, state.lock()) {
                        ui.refresh(&s, true, now);
                    }
                }
            }
            None => {}
        }
        match event {
            Event::NewEvents(StartCause::Init) => {
                let Ok(s) = state.lock() else { return };
                match Ui::new(&s, tap.is_some(), perms) {
                    Ok(u) => ui = Some(u),
                    Err(e) => {
                        eprintln!("[unikey-macos] {e:#}");
                        *flow = ControlFlow::Exit;
                    }
                }
            }
            Event::UserEvent(UserEvent::Refresh) => {
                if let (Some(ui), Ok(s)) = (&ui, state.lock()) {
                    ui.refresh(&s, tap.is_some(), perms);
                }
            }
            Event::UserEvent(UserEvent::Menu(e)) => {
                if let (Some(ui), Ok(mut s)) = (&ui, state.lock()) {
                    if !ui.on_menu(&e.id, &mut s, tap.is_some(), perms) {
                        *flow = ControlFlow::Exit;
                    }
                }
            }
            _ => {}
        }
    })
}
