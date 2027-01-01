// =============================================================================
// EH3D-DRILLPRO - tests/exit_stop.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Ending the program with a machine at work: the stop is asked and has left before the program goes. Simulator and a stand-in server only.
//! `stop_for_exit` stops everything in the process, so the tests here take turns.

use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU16, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};
use eh3d_drillpro::protocol::job::{Item, Pause};
use eh3d_drillpro::protocol::{Limits, ModemStatus, Simulator, Transport};
use eh3d_drillpro::runner::{stop_for_exit, RealRun, RunState, TeachSession, TeachState};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What is seen of the simulated machine from outside.
#[derive(Default)]
struct Watch {
    x: AtomicI64,
    writes: AtomicUsize,
    /// The writes still let through before the link is held (`usize::MAX`: never).
    hold_after: AtomicUsize,
    held: AtomicBool,
    /// The next write panics, once.
    panic: AtomicBool,
    panicked: AtomicBool,
    after_panic: Mutex<Vec<u8>>,
}

struct Watched(Simulator, Arc<Watch>);

impl Transport for Watched {
    fn set_dtr(&mut self, on: bool) -> io::Result<()> {
        self.0.set_dtr(on)
    }
    fn write_byte(&mut self, byte: u8) -> io::Result<()> {
        let w = &self.1;
        if w.panic.swap(false, Ordering::SeqCst) {
            w.panicked.store(true, Ordering::SeqCst);
            panic!("the link broke in the middle of a move");
        }
        if w.panicked.load(Ordering::SeqCst) {
            w.after_panic.lock().unwrap().push(byte);
        }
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
        self.0.write_byte(byte)?;
        w.x.store(self.0.x_steps, Ordering::SeqCst);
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

/// A hand session over a watched simulator, homed and with the head 20 mm away from home in X.
#[allow(clippy::field_reassign_with_default)]
fn away_from_home() -> (TeachSession, Arc<Watch>) {
    let mut config = ConnectionConfig::default();
    config.tuning.cancel_piece_steps = 50;
    let jm = eh3d_drillpro::job::job_machine(
        None,
        eh3d_drillpro::protocol::motion::Geometry::default(),
        &config,
        1.6,
    );
    let watch = Arc::new(Watch::default());
    watch.hold_after.store(usize::MAX, Ordering::SeqCst);
    let mut simulator = Simulator::default();
    simulator.limits = Some(Limits { x: 0, y: 0, z: 0 });
    let session = TeachSession::start_with_link(
        Some(Box::new(Watched(simulator, watch.clone()))),
        config,
        jm,
        (100.0, 100.0),
        (0.0, 0.0),
    );
    until("never ready", || session.state() == TeachState::Ready);
    session.jog(20.0, 0.0, 0.0);
    settle(&watch);
    assert!(watch.x.load(Ordering::SeqCst) > 0);
    (session, watch)
}

#[test]
fn dropping_a_session_on_its_way_home_returns_after_the_stop_has_left() {
    let _turn = turn();
    let (session, watch) = away_from_home();
    watch.hold_after.store(200, Ordering::SeqCst);
    session.end();
    until("never on the way", || watch.held.load(Ordering::SeqCst));
    let released = Arc::new(AtomicBool::new(false));
    let (w, r) = (watch.clone(), released.clone());
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        r.store(true, Ordering::SeqCst);
        w.held.store(false, Ordering::SeqCst);
    });
    drop(session);
    // a program ends right after this: nothing may be left to be sent
    assert!(
        released.load(Ordering::SeqCst),
        "the drop did not wait for the thread that stops the machine"
    );
    let sent = watch.writes.load(Ordering::SeqCst);
    releaser.join().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(watch.writes.load(Ordering::SeqCst), sent);
    assert!(
        watch.x.load(Ordering::SeqCst) > 0,
        "the way home was not cut"
    );
}

#[test]
fn ending_the_program_stops_an_idle_hand_session_and_a_job_of_this_computer() {
    let _turn = turn();
    let (session, _watch) = away_from_home();
    let run = RealRun::start(
        ConnectionConfig::default(),
        vec![Item::Pause(Pause::SpindleStart)],
    );
    until("no dialog", || {
        run.state() == RunState::WaitPause(Pause::SpindleStart)
    });
    assert!(stop_for_exit(Duration::from_secs(30)));
    assert_eq!(run.state(), RunState::Cancelled);
    assert_eq!(session.state(), TeachState::Finished);
}

#[test]
fn an_internal_error_while_the_head_is_moved_by_hand_stops_the_machine() {
    let _turn = turn();
    let (session, watch) = away_from_home();
    watch.panic.store(true, Ordering::SeqCst);
    session.jog(5.0, 0.0, 0.0);
    until("the session never fails", || {
        matches!(session.state(), TeachState::Failed(_))
    });
    let TeachState::Failed(why) = session.state() else {
        unreachable!();
    };
    assert!(why.contains("internal error"), "{why}");
    let sent = watch.after_panic.lock().unwrap();
    assert!(
        sent.contains(&eh3d_drillpro::protocol::bits::LATCH_B_IDLE),
        "no stop after the panic: {sent:?}"
    );
}

/// A stand-in for the server whose job is running and that answers its cancel and the stop of the machine with `stops`.
fn server_job(stops: Arc<AtomicU16>, seen: Arc<AtomicUsize>) -> RealRun {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { return };
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).unwrap_or(0);
            let text = String::from_utf8_lossy(&buf[..n]).to_string();
            let line = text.lines().next().unwrap_or("");
            let status = if line.contains("/cancel ") || line.contains("/stop ") {
                stops.load(Ordering::SeqCst)
            } else if line.contains("/head/status ") {
                404
            } else {
                200
            };
            if line.starts_with("GET /api/v1/jobs/j1 ") {
                seen.fetch_add(1, Ordering::SeqCst);
            }
            let body = r#"{"id":"j1","view":{},"state":"running"}"#;
            let _ = write!(
                s,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let config = ConnectionConfig {
        kind: Kind::Server,
        server_address: address,
        server_machine: "m".into(),
        server_token: "t".into(),
        server_retries: 0,
        server_timeout_s: 2,
        ..Default::default()
    };
    RealRun::start_on_server(config, serde_json::json!({"kind": "drill"}), vec![], 1)
}

#[test]
fn ending_the_program_waits_for_a_stop_asked_of_the_server_and_asks_none_of_its_own() {
    let _turn = turn();
    let (stops, seen) = (Arc::new(AtomicU16::new(503)), Arc::new(AtomicUsize::new(0)));
    let run = server_job(stops.clone(), seen.clone());
    until("the job is read", || seen.load(Ordering::SeqCst) >= 1);
    // no stop was asked for: the job goes on at the server and nothing holds the end
    assert!(stop_for_exit(Duration::from_millis(200)));
    assert!(!run.stop_asked());
    run.cancel();
    assert!(
        !stop_for_exit(Duration::from_millis(300)),
        "told as delivered"
    );
    stops.store(200, Ordering::SeqCst);
    assert!(stop_for_exit(Duration::from_secs(30)));
    assert!(!run.stop_undelivered());
}
