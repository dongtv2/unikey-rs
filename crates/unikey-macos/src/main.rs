// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

#[cfg(target_os = "macos")]
mod app;
mod handler;
mod launchagent;
#[cfg(target_os = "macos")]
mod permissions;
mod state;
#[cfg(target_os = "macos")]
mod tap;

use anyhow::Result;
use clap::Parser;
use unikey_core::{Engine, InputMethod, Options};
use unikey_platform::config::{AppConfig, InputMethodArg};

#[derive(Debug, Parser)]
#[command(
    name = "unikey-macos",
    version,
    about = "Vietnamese Telex/VNI input for macOS (CGEventTap)"
)]
struct Cli {
    /// Input method: telex, simple-telex, simple-telex2, vni
    #[arg(short = 'm', long)]
    input_method: Option<InputMethodArg>,

    /// Use modern tone placement (hoà, khoẻ, thuỷ) instead of classic (hòa, khỏe, thủy)
    #[arg(long)]
    modern_tone: Option<bool>,

    /// Start Unikey-RS at login (writes a LaunchAgent) and exit
    #[arg(long)]
    install_agent: bool,

    /// Stop starting Unikey-RS at login and exit
    #[arg(long)]
    uninstall_agent: bool,

    /// Set by the app when it restarts itself after a permission change
    #[arg(long, hide = true)]
    relaunched: bool,

    /// Print which macOS permissions this app has and exit
    #[arg(long)]
    check_permissions: bool,

    /// Run the built-in Vietnamese engine self-test and exit (needs no permissions)
    #[arg(long)]
    self_test: bool,
}

fn run_self_test() {
    let mut telex = Engine::new(Options {
        input_method: InputMethod::Telex,
        ..Options::default()
    });
    let telex_out = telex.type_sequence("vieetj nam tieengs vieetj dduwowngf phoos software ");
    assert_eq!(telex_out, "việt nam tiếng việt đường phố software ");

    let mut vni = Engine::new(Options {
        input_method: InputMethod::Vni,
        ..Options::default()
    });
    let vni_out = vni.type_sequence("tie6ng1 vie6t5 ngu7o7i2 vie6t5");
    assert_eq!(vni_out, "tiếng việt người việt");

    println!("Self-test PASS:\n  Telex: `{telex_out}`\n  VNI:   `{vni_out}`");
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.self_test {
        run_self_test();
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    if cli.check_permissions {
        let p = permissions::Permissions::check();
        println!(
            "Trợ năng (Accessibility):       {}",
            if p.accessibility {
                "đã cấp"
            } else {
                "CHƯA"
            }
        );
        println!(
            "Giám sát đầu vào (Input Mon.):  {}",
            if p.input_monitoring {
                "đã cấp"
            } else {
                "CHƯA"
            }
        );
        return Ok(());
    }
    if cli.install_agent {
        let path = launchagent::install()?;
        println!(
            "Đã ghi {}; Unikey-RS sẽ tự chạy ở lần đăng nhập sau.",
            path.display()
        );
        return Ok(());
    }
    if cli.uninstall_agent {
        launchagent::uninstall()?;
        println!("Đã tắt tự khởi động cùng macOS.");
        return Ok(());
    }

    let mut cfg = AppConfig::load_or_default()?;
    if let Some(im) = cli.input_method {
        cfg.input_method = im;
    }
    if let Some(mt) = cli.modern_tone {
        cfg.modern_tone = mt;
    }

    #[cfg(target_os = "macos")]
    {
        // Two copies would each rewrite every key press.
        let Some(_lock) = single_instance()? else {
            eprintln!("Unikey-RS đang chạy rồi.");
            return Ok(());
        };
        app::run(cfg, cli.relaunched)
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = cfg;
        anyhow::bail!("unikey-macos only runs on macOS; use unikey-daemon on Linux")
    }
}

/// Hold an exclusive lock for the life of the process; `None` if another copy has it.
#[cfg(target_os = "macos")]
fn single_instance() -> Result<Option<std::fs::File>> {
    use anyhow::Context;
    let dir = AppConfig::config_path()
        .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
        .context("No home directory")?;
    std::fs::create_dir_all(&dir)?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("unikey-macos.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
    }
}
