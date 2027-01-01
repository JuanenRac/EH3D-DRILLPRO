// =============================================================================
// EH3D-DRILLPRO - tests/manual_motion.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The head moved by hand from the Offset Teach window, watched on the built-in simulator: where the machine really is, and stopping it.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eh3d_drillpro::app::Input;
use eh3d_drillpro::classic::engine::ClassicEngine;
use eh3d_drillpro::classic::ClassicApp;
use eh3d_drillpro::i18n::Lang;
use eh3d_drillpro::protocol::connection::ConnectionConfig;
use eh3d_drillpro::protocol::{Limits, ModemStatus, Simulator, Transport};
use eh3d_drillpro::runner::TeachState;
use eh3d_drillpro::screen::Screen;
use eh3d_drillpro::textapp::TextApp;

/// What is seen of the simulated machine from outside.
#[derive(Default)]
struct Watch {
    x: AtomicI64,
    y: AtomicI64,
    writes: AtomicUsize,
    /// The writes still let through before the link is held (`usize::MAX`: never).
    hold_after: AtomicUsize,
    held: AtomicBool,
    /// The link is gone: nothing leaves any more.
    gone: AtomicBool,
}

fn gone() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "the port is gone")
}

struct Watched(Simulator, Arc<Watch>);

impl Transport for Watched {
    fn set_dtr(&mut self, on: bool) -> io::Result<()> {
        if self.1.gone.load(Ordering::SeqCst) {
            return Err(gone());
        }
        self.0.set_dtr(on)
    }
    fn write_byte(&mut self, byte: u8) -> io::Result<()> {
        let w = &self.1;
        if w.hold_after.load(Ordering::SeqCst) != usize::MAX {
            if w.hold_after.load(Ordering::SeqCst) == 0 {
                w.held.store(true, Ordering::SeqCst);
                let t0 = Instant::now();
                while w.held.load(Ordering::SeqCst) && t0.elapsed() < Duration::from_secs(20) {
                    std::thread::sleep(Duration::from_millis(1));
                }
                w.hold_after.store(usize::MAX, Ordering::SeqCst);
            } else {
                w.hold_after.fetch_sub(1, Ordering::SeqCst);
            }
        }
        if w.gone.load(Ordering::SeqCst) {
            return Err(gone());
        }
        self.0.write_byte(byte)?;
        w.x.store(self.0.x_steps, Ordering::SeqCst);
        w.y.store(self.0.y_steps, Ordering::SeqCst);
        w.writes.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn status(&mut self) -> io::Result<ModemStatus> {
        self.0.status()
    }
    fn sleep_us(&mut self, us: u64) {
        self.0.sleep_us(us)
    }
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d-manual-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let testdata = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
    for f in ["DRILLPRO.DCF", "DRILLPRO.FMT", "DRILLPRO.DTD"] {
        std::fs::copy(testdata.join(f), dir.join(f)).unwrap();
    }
    dir
}

/// The classic screens over a watched simulator.
#[allow(clippy::field_reassign_with_default)]
fn app(tag: &str) -> (ClassicApp, Arc<Watch>) {
    let mut a = ClassicApp::new(Lang::En, &scratch(tag));
    let mut config = ConnectionConfig::default();
    config.tuning.cancel_piece_steps = 50;
    a.engine.set_connection(config);
    let watch = Arc::new(Watch::default());
    watch.hold_after.store(usize::MAX, Ordering::SeqCst);
    let mut simulator = Simulator::default();
    simulator.limits = Some(Limits { x: 0, y: 0, z: 0 });
    a.engine
        .set_teach_link(Box::new(Watched(simulator, watch.clone())));
    (a, watch)
}

fn press(a: &mut ClassicApp, keys: &str) {
    for c in keys.chars() {
        a.handle(Input::Char(c));
    }
}

fn text(a: &ClassicApp) -> String {
    let mut s = Screen::default();
    a.render(&mut s);
    s.to_text()
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !done() {
        assert!(t0.elapsed() < Duration::from_secs(60), "{what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Waits until nothing has been written for a while.
fn settle(w: &Watch) {
    let mut last = w.writes.load(Ordering::SeqCst);
    let mut since = Instant::now();
    until("the machine never rests", || {
        let now = w.writes.load(Ordering::SeqCst);
        if now != last {
            (last, since) = (now, Instant::now());
        }
        since.elapsed() > Duration::from_millis(600)
    });
}

fn ready(a: &ClassicApp, w: &Watch) {
    until("never ready", || {
        a.engine.teach_state() == Some(TeachState::Ready)
    });
    settle(w);
}

fn x(w: &Watch) -> i64 {
    w.x.load(Ordering::SeqCst)
}

/// The steps of X of one move of 1000 mil.
fn thousand_mil(tag: &str) -> i64 {
    let (mut a, w) = app(tag);
    press(&mut a, "oy");
    ready(&a, &w);
    assert_eq!(x(&w), 0, "the reference run ends at home");
    press(&mut a, "d");
    settle(&w);
    assert!(x(&w) > 500, "{}", x(&w));
    x(&w)
}

#[test]
fn keeping_the_old_offset_takes_the_head_there_and_never_adds_it_twice() {
    let thousand = thousand_mil("twice-ref");
    let (mut a, w) = app("twice");
    // the shipped machine file has an offset of 2.5 mm: 98 mil
    press(&mut a, "on");
    ready(&a, &w);
    let old = thousand * 98 / 1000;
    assert!(
        (x(&w) - old).abs() <= 2,
        "the window shows 002.49 and the head is at {} steps, not {old}",
        x(&w)
    );
    press(&mut a, "d");
    settle(&w);
    assert!((x(&w) - old - thousand).abs() <= 2, "{}", x(&w));
    assert!(text(&a).contains("X: 027.89"), "{}", text(&a));
}

#[test]
fn escape_stops_a_move_of_the_head() {
    let thousand = thousand_mil("esc-ref");
    let (mut a, w) = app("esc");
    press(&mut a, "oy");
    ready(&a, &w);
    w.hold_after.store(200, Ordering::SeqCst);
    press(&mut a, "d");
    until("no move", || w.held.load(Ordering::SeqCst));
    a.handle(Input::Esc);
    w.held.store(false, Ordering::SeqCst);
    settle(&w);
    assert!(
        x(&w) < thousand / 2,
        "the move went on to {} of {thousand} steps",
        x(&w)
    );
    // the window says so and a second Esc closes it
    assert!(text(&a).contains("Stopped"), "{}", text(&a));
    press(&mut a, "d");
    settle(&w);
    assert!(x(&w) < thousand / 2, "moved after the stop: {}", x(&w));
    a.handle(Input::Esc);
    assert!(!text(&a).contains("Offset Teach"), "{}", text(&a));
}

#[test]
fn a_failure_on_the_way_home_is_told_after_the_window_closed() {
    let (mut a, w) = app("way-home");
    press(&mut a, "oy");
    ready(&a, &w);
    press(&mut a, "d");
    settle(&w);
    w.gone.store(true, Ordering::SeqCst);
    // the head is at rest: Esc closes the window and sends it home
    a.handle(Input::Esc);
    assert!(!text(&a).contains("Offset Teach"), "{}", text(&a));
    until("the way home never fails", || {
        matches!(a.engine.teach_state(), Some(TeachState::Failed(_)))
    });
    a.tick();
    assert!(text(&a).contains("returning to the origin"), "{}", text(&a));
    // it is told once
    a.handle(Input::Enter);
    a.tick();
    assert!(
        !text(&a).contains("returning to the origin"),
        "{}",
        text(&a)
    );
}

#[test]
fn presses_during_a_move_are_not_queued() {
    let thousand = thousand_mil("queue-ref");
    let (mut a, w) = app("queue");
    press(&mut a, "oy");
    ready(&a, &w);
    w.hold_after.store(200, Ordering::SeqCst);
    press(&mut a, "d");
    until("no move", || w.held.load(Ordering::SeqCst));
    press(&mut a, "dddd");
    w.held.store(false, Ordering::SeqCst);
    settle(&w);
    assert_eq!(x(&w), thousand);
    assert!(text(&a).contains("X: 025.40"), "{}", text(&a));
}
