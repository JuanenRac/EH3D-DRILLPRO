// =============================================================================
// EH3D-DRILLPRO - protocol/tests/job_guards.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What a job checks while it runs and how it goes over a table that is not flat, on a stand-in control unit.

use std::io;

use eh3d_drillpro_protocol::connection::{save_connection, ConnectionConfig};
use eh3d_drillpro_protocol::execute::{run_items_resting, Hooks};
use eh3d_drillpro_protocol::job::{
    plan_drill_job_marked, Item, JobHole, JobMachine, JobTool, Pause,
};
use eh3d_drillpro_protocol::motion::Geometry;
use eh3d_drillpro_protocol::safety::{Machine, Verified};
use eh3d_drillpro_protocol::tuning::Tuning;
use eh3d_drillpro_protocol::{ModemStatus, Pacing, Simulator, Transport};

/// The simulator, with a fault line that goes up after some bytes, a handshake that takes its time and the height of the head on its way from the
/// first hole to the second.
#[derive(Default)]
struct Unit {
    sim: Simulator,
    fault_after: Option<usize>,
    answers_after_us: u64,
    dtr_up_at: u64,
    highest: i64,
    drilled: bool,
    travel_z: Option<i64>,
}

impl Transport for Unit {
    fn set_dtr(&mut self, on: bool) -> io::Result<()> {
        if on {
            self.dtr_up_at = self.sim.elapsed_us;
        }
        self.sim.set_dtr(on)
    }
    fn write_byte(&mut self, byte: u8) -> io::Result<()> {
        let x = self.sim.x_steps;
        self.sim.write_byte(byte)?;
        // Z grows downwards: far below the highest point reached means a hole is being drilled, and the next X step is the way to the next one
        self.highest = self.highest.min(self.sim.z_steps);
        self.drilled |= self.sim.z_steps - self.highest > 500;
        if self.drilled && self.sim.x_steps != x && self.travel_z.is_none() {
            self.travel_z = Some(self.sim.z_steps);
        }
        Ok(())
    }
    fn status(&mut self) -> io::Result<ModemStatus> {
        let mut status = self.sim.status()?;
        if self.sim.elapsed_us < self.dtr_up_at + self.answers_after_us {
            status.dcd = false;
        }
        if matches!(self.fault_after, Some(n) if self.sim.sent.len() > n) {
            status.dcd = true;
        }
        Ok(status)
    }
    fn sleep_us(&mut self, us: u64) {
        self.sim.sleep_us(us)
    }
}

struct Quiet;

impl Hooks for Quiet {
    fn pause(&mut self, _: Pause) -> bool {
        true
    }
    fn progress(&mut self, _: usize, _: usize) {}
    fn cancelled(&mut self) -> bool {
        false
    }
}

fn shop() -> JobMachine {
    JobMachine {
        geometry: Geometry::with_correction(1.0, 1.0, 1.0),
        offset_mm: (2.5, 2.5),
        max_depth_mm: 37.3,
        base_mm: 12.0,
        board_mm: 1.6,
        distance_tool_board_mm: 16.0,
        xy_search_steps: 26_613,
    }
}

fn job(lifts: &[f64]) -> (Vec<Item>, Vec<usize>) {
    let tools = [JobTool {
        number: 1,
        extra_stroke_mm: 0.5,
        feed_mm_min: 1000,
        spindle_rpm: 60_000,
    }];
    let holes: Vec<JobHole> = [10.0, 30.0, 50.0]
        .iter()
        .map(|&x_mm| JobHole {
            tool: 1,
            x_mm,
            y_mm: 10.0,
        })
        .collect();
    plan_drill_job_marked(&shop(), &tools, &holes, lifts, None)
}

fn run(unit: Unit, job: &(Vec<Item>, Vec<usize>), check: bool) -> (Result<(), String>, Unit) {
    let mut m = Machine::new(unit);
    m.set_pacing(Pacing::Bytes);
    m.set_tuning(Tuning {
        job_fault_check: check,
        ..Tuning::default()
    });
    m.connect().unwrap();
    m.arm(Verified::all()).unwrap();
    let ended = run_items_resting(&mut m, &job.0, &job.1, &mut Quiet)
        .map(|_| ())
        .map_err(|e| e.to_string());
    (ended, m.into_transport())
}

#[test]
fn a_fault_of_the_control_unit_stops_the_job() {
    let holes = job(&[0.0; 3]);
    let (ended, clean) = run(Unit::default(), &holes, true);
    assert_eq!(ended, Ok(()));
    let faulty = || Unit {
        fault_after: Some(clean.sim.sent.len() / 2),
        ..Unit::default()
    };
    let (ended, unit) = run(faulty(), &holes, true);
    assert!(ended.is_err(), "the job went on after the fault");
    // the drivers go off, and then the spindle is released
    assert!(unit.sim.sent.iter().rev().take(2).any(|&b| b == 0xC0));
    assert!(unit.sim.sent.len() < clean.sim.sent.len());
    // with the check switched off the line is not looked at
    let (ended, _) = run(faulty(), &holes, false);
    assert_eq!(ended, Ok(()));
}

#[test]
fn a_control_unit_that_answers_late_is_still_connected() {
    let unit = Unit {
        answers_after_us: 250_000,
        ..Unit::default()
    };
    assert!(Machine::new(unit).connect().is_ok());
}

#[test]
fn the_head_rises_before_it_goes_to_a_higher_point_of_the_table() {
    let height_on_the_way = |lifts: &[f64]| {
        let (ended, unit) = run(Unit::default(), &job(lifts), true);
        assert_eq!(ended, Ok(()));
        unit.travel_z.expect("a travel to the second hole")
    };
    let flat = height_on_the_way(&[0.0, 0.0, 0.0]);
    let raised = height_on_the_way(&[0.0, 2.0, 0.0]);
    let two_mm = i64::from(shop().geometry.z_steps(2.0));
    assert!(raised <= flat - two_mm + 1, "flat {flat}, raised {raised}");
}

#[test]
fn a_machine_file_that_cannot_be_read_is_not_written_over() {
    let path = std::env::temp_dir().join(format!("eh3d-machine-{}.cfg", std::process::id()));
    std::fs::write(&path, [b'#', 0xFF, b'\n']).unwrap();
    assert!(save_connection(Some(&path), &ConnectionConfig::default()).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), [b'#', 0xFF, b'\n']);
    std::fs::remove_file(&path).unwrap();
}
