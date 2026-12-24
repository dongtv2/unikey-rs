// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan
// Rust port (modified, 2026) of ukengine from ibus-unikey.
// Original ukengine: Copyright (C) 2000-2005 Pham Kim Long, LGPL-2.0-or-later.

//! `unikey-core` — Pure Rust port of the Unikey (`ukengine`) Vietnamese input engine.

pub mod engine;
pub mod input;
pub mod lexi;
pub mod tables;

pub use engine::{Engine, Options, ProcessResult};
pub use input::InputMethod;

#[cfg(test)]
mod tests;
