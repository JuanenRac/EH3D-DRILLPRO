// =============================================================================
// EH3D-DRILLPRO - tests/job_limits.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What keeps a job on a real machine inside it: the places of the tool changer of every tool, and the machine file that gives the table.

use std::path::Path;

use eh3d_drillpro::classic::engine::ClassicEngine;
use eh3d_drillpro::classic::ClassicApp;
use eh3d_drillpro::config::{rack_line, MachineSettings, RackSetup};
use eh3d_drillpro::i18n::Lang;
use eh3d_drillpro::job::{job_rack_for, JobOptions, RackRefusal};
use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};

fn testdata() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata"))
}

/// The shipped machine with a bar of five places of which `missing` has no position.
fn changer(missing: usize) -> MachineSettings {
    let text: String = std::fs::read(testdata().join("DRILLPRO.DCF"))
        .unwrap()
        .iter()
        .map(|&c| c as char)
        .collect();
    let mut m = eh3d_drillpro::config::parse(&text)
        .and_then(|c| c.settings())
        .unwrap();
    m.clip_mm = (300.0, 200.0);
    m.z_max_depth_mm = 40.0;
    m.auto_change = true;
    m.rack = RackSetup::default();
    m.atc = rack_line((320.0, 40.0, 30.0), (320.0, 120.0, 30.0), 5);
    m.atc.retain(|a| usize::from(a.index) != missing);
    m
}

#[test]
fn a_tool_with_no_place_given_needs_its_own_place_to_exist() {
    // tool 1 is in place 4; tool 2 goes to the place of its turn, which the bar does not define
    let partly = JobOptions {
        rack_slots: vec![(1, 4)],
        ..JobOptions::default()
    };
    assert_eq!(
        job_rack_for(Some(&changer(2)), 2, &partly),
        Err(RackRefusal::Gap(2))
    );
    let carried = JobOptions {
        rack_carry_slot: Some(1),
        ..JobOptions::default()
    };
    assert_eq!(
        job_rack_for(Some(&changer(2)), 3, &carried),
        Err(RackRefusal::Gap(2))
    );
}

#[test]
fn a_machine_of_this_computer_is_not_started_without_its_machine_file() {
    let dir = std::env::temp_dir().join(format!("eh3d-nofile-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["DRILLPRO.FMT", "DRILLPRO.DTD", "T1.NCD"] {
        std::fs::copy(testdata().join(f), dir.join(f)).unwrap();
    }
    std::fs::write(dir.join("DRILLPRO.DCF"), "not a machine file\n").unwrap();
    let mut a = ClassicApp::new(Lang::En, &dir);
    assert!(a.engine.settings().is_none());
    a.load_file(&dir.join("T1.NCD"));
    a.engine.set_connection(ConnectionConfig {
        kind: Kind::Rs232,
        ..ConnectionConfig::default()
    });
    a.engine.start();
    assert_eq!(a.engine.error(), Some("Configuration file not found"));
    assert!(a.engine.pending_summary().is_none() && !a.engine.is_real_job());
}
