// =============================================================================
// EH3D-DRILLPRO - protocol/tests/stop_latency.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! How soon a stop is obeyed while a drill goes down, a spindle comes up or an axis is searched: on a simulator that keeps its own clock. Not tried on a
//! machine.

use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;

use eh3d_drillpro_protocol::bits::{Z_NEG, Z_POS};
use eh3d_drillpro_protocol::execute::{run_items, Hooks, Outcome};
use eh3d_drillpro_protocol::job::{Item, Pause};
use eh3d_drillpro_protocol::latches::{Latches, Op, A_SPINDLE_RUN, B_SPINDLE_BRAKE};
use eh3d_drillpro_protocol::safety::{Machine, Verified};
use eh3d_drillpro_protocol::{ModemStatus, Pacing, Simulator, Step, Transport};

/// The most that may pass between the stop being asked and the job giving up, in microseconds.
const LIMIT_US: u64 = 150_000;

/// The simulator with a clock the operator can look at.
struct Timed {
    sim: Simulator,
    clock: Rc<Cell<u64>>,
    sent: Rc<RefCell<Vec<u8>>>,
}

impl Transport for Timed {
    fn set_dtr(&mut self, on: bool) -> io::Result<()> {
        self.sim.set_dtr(on)
    }
    fn write_byte(&mut self, byte: u8) -> io::Result<()> {
        self.sent.borrow_mut().push(byte);
        self.sim.write_byte(byte)
    }
    fn status(&mut self) -> io::Result<ModemStatus> {
        self.sim.status()
    }
    fn sleep_us(&mut self, us: u64) {
        self.clock.set(self.clock.get() + us);
        self.sim.sleep_us(us)
    }
}

/// Presses the stop once the clock of the machine reaches `at`.
struct StopAt {
    clock: Rc<Cell<u64>>,
    at: u64,
}

impl Hooks for StopAt {
    fn pause(&mut self, _: Pause) -> bool {
        true
    }
    fn progress(&mut self, _: usize, _: usize) {}
    fn cancelled(&mut self) -> bool {
        self.clock.get() >= self.at
    }
}

struct Ran {
    outcome: Outcome,
    /// The time the job took, and the bytes it sent.
    took_us: u64,
    sent: Vec<u8>,
}

fn run(items: &[Item], pacing: Pacing, home_signal: bool, stop_after_us: u64) -> Ran {
    let clock = Rc::new(Cell::new(0));
    let sent = Rc::new(RefCell::new(Vec::new()));
    let mut m = Machine::new(Timed {
        sim: Simulator::default(),
        clock: clock.clone(),
        sent: sent.clone(),
    });
    m.set_pacing(pacing);
    m.set_home_signal(home_signal);
    m.connect().unwrap();
    m.arm(Verified::all()).unwrap();
    sent.borrow_mut().clear();
    let start = clock.get();
    let mut operator = StopAt {
        clock: clock.clone(),
        at: start.saturating_add(stop_after_us),
    };
    let outcome = run_items(&mut m, items, &mut operator).unwrap();
    let sent = sent.borrow().clone();
    Ran {
        outcome,
        took_us: clock.get() - start,
        sent,
    }
}

/// A plunge of 900 steps at about 500 mm/min: a little over three seconds, and less than one `cancel_piece_steps`.
fn plunge() -> Vec<Step> {
    vec![
        Step {
            byte: Z_POS,
            delay_us: 3600.0
        };
        900
    ]
}

/// The last byte written to the first output latch.
fn latch_a(sent: &[u8]) -> Option<u8> {
    sent.iter().rev().copied().find(|b| b & 0xC0 == 0x80)
}

#[test]
fn a_stop_in_the_middle_of_a_plunge_is_obeyed_at_once() {
    // Z goes out byte by byte on both kinds of connection
    for pacing in [Pacing::Bytes, Pacing::StreamKeepDir] {
        let r = run(&[Item::Steps(plunge())], pacing, false, 500_000);
        assert_eq!(r.outcome, Outcome::Cancelled);
        assert!(r.took_us <= 500_000 + LIMIT_US, "{pacing:?}: {}", r.took_us);
    }
}

#[test]
fn a_plunge_that_is_not_stopped_goes_out_as_it_is_planned() {
    let r = run(&[Item::Steps(plunge())], Pacing::Bytes, false, u64::MAX / 2);
    assert_eq!(r.outcome, Outcome::Completed);
    assert_eq!(r.took_us, 900 * 3600);
    assert_eq!(r.sent, vec![Z_POS; 900]);
}

#[test]
fn a_stop_during_the_start_of_the_spindle_is_obeyed_at_once_and_stops_it() {
    let start = Latches::default().spindle_on(6, 3_000_000).ops;
    let r = run(
        &[Item::Latch(start), Item::Steps(plunge())],
        Pacing::Bytes,
        false,
        600_000,
    );
    assert_eq!(r.outcome, Outcome::Cancelled);
    assert!(r.took_us <= 600_000 + LIMIT_US, "{}", r.took_us);
    assert_eq!(latch_a(&r.sent).map(|b| b & A_SPINDLE_RUN), Some(0));
    assert!(!r.sent.contains(&Z_POS), "nothing goes down afterwards");
}

#[test]
fn the_braking_of_the_spindle_is_not_cut_short() {
    let running = Latches { a: 0x90, b: 0xF8 };
    let stop = running.spindle_off(1_000_000).ops;
    let release = stop
        .iter()
        .rev()
        .find_map(|op| match op {
            Op::Send(b) => Some(*b),
            Op::WaitUs(_) => None,
        })
        .unwrap();
    assert_eq!(release & B_SPINDLE_BRAKE, 0);
    let r = run(
        &[Item::Latch(stop), Item::Steps(plunge())],
        Pacing::Bytes,
        false,
        200_000,
    );
    assert_eq!(r.outcome, Outcome::Cancelled);
    assert!(r.took_us >= 1_000_000, "{}", r.took_us);
    assert!(r.sent.contains(&release), "the brake is released");
    assert!(!r.sent.contains(&Z_POS));
}

#[test]
fn a_stop_during_a_slow_search_or_seek_of_z_is_obeyed_at_once() {
    let up = vec![
        Step {
            byte: Z_NEG,
            delay_us: 1111.0
        };
        2150
    ];
    for (item, home_signal) in [
        (Item::Search(up.clone()), true),
        (Item::Search(up.clone()), false),
        (Item::Seek(up.clone()), false),
    ] {
        for pacing in [Pacing::Bytes, Pacing::StreamKeepDir] {
            let r = run(std::slice::from_ref(&item), pacing, home_signal, 500_000);
            assert_eq!(r.outcome, Outcome::Cancelled);
            assert!(r.took_us <= 500_000 + LIMIT_US, "{pacing:?}: {}", r.took_us);
        }
    }
}
