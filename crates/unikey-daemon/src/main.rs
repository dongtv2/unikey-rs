// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

mod config;
mod daemon;
mod emitter;
mod keymap;
mod layout;
mod tray;
mod xkb;

use anyhow::Result;
use clap::Parser;
use config::{AppConfig, InputMethodArg, OutputMode};
use unikey_core::{Engine, InputMethod, Options};

#[derive(Debug, Parser)]
#[command(
    name = "unikey-daemon",
    version,
    about = "Native Rust Vietnamese IME daemon (evdev + uinput) for GNOME Wayland & Warp"
)]
struct Cli {
    /// Input method: telex, simple-telex, simple-telex2, vni
    #[arg(short = 'm', long)]
    input_method: Option<InputMethodArg>,

    /// Unicode output mode: xkb (unikeyvn layout), hex (GNOME/GTK), warp (wl-copy + Ctrl+Shift+V), clipboard (wl-copy + Ctrl+V)
    #[arg(short = 'o', long)]
    output_mode: Option<OutputMode>,

    /// Use modern tone placement (hoà, khoẻ, thuỷ) instead of classic (hòa, khỏe, thủy)
    #[arg(long)]
    modern_tone: Option<bool>,

    /// List accessible physical keyboards in /dev/input/event* and exit
    #[arg(long)]
    list_devices: bool,

    /// Run built-in Vietnamese engine self-test and exit (no /dev/uinput needed)
    #[arg(long)]
    self_test: bool,

    /// Print the `unikeyvn` XKB symbols file and exit
    #[arg(long)]
    print_xkb: bool,

    /// Report whether the `unikeyvn` layout is loaded and selected, then exit
    #[arg(long)]
    check_layout: bool,
}

fn run_self_test() -> Result<()> {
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

    println!("Self-test PASS:");
    println!("  Telex: `{telex_out}`");
    println!("  VNI:   `{vni_out}`");
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.print_xkb {
        print!("{}", xkb::symbols());
        return Ok(());
    }
    if cli.check_layout {
        layout::report();
        return Ok(());
    }
    if cli.self_test {
        return run_self_test();
    }
    if cli.list_devices {
        daemon::list_keyboards();
        return Ok(());
    }

    let mut cfg = AppConfig::load_or_default()?;
    if let Some(im) = cli.input_method {
        cfg.input_method = im;
    }
    if let Some(om) = cli.output_mode {
        cfg.output_mode = om;
    }
    if let Some(mt) = cli.modern_tone {
        cfg.modern_tone = mt;
    }

    daemon::run(cfg)
}
