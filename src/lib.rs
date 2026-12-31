// =============================================================================
// EH3D-DRILLPRO - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! File formats used by the Bungard drilling workflow.

pub mod app;
pub mod classic;
pub mod cli;
pub mod crash;
pub mod drill_format;
pub mod dryrun;
pub mod eh3dfile;
pub mod hold;
pub use eh3d_bungard_formats::config;
pub mod i18n;
pub mod input_guard;
pub mod job;
mod layers;
pub mod progress;
pub use eh3d_bungard_formats::ncd;
/// The machine protocol library, re-exported under its old path.
pub use eh3d_drillpro_protocol as protocol;
pub mod runlog;
pub mod runner;
pub mod screen;
pub mod server_link;
pub mod server_wire;
pub mod summary;
pub mod textapp;
pub mod texts;
pub mod work_contract;
pub use eh3d_bungard_formats::drill_tools as tools;

#[cfg(feature = "console")]
pub mod console;

#[cfg(feature = "gui")]
pub mod gui;
