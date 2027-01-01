// =============================================================================
// EH3D-DRILLPRO - tests/server_stop.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A job followed on the server while the server answers 503, 429 or 401: it stays followed and it can still be stopped. A stand-in server.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};
use eh3d_drillpro::runner::{RealRun, RunState};

#[derive(Default)]
struct Server {
    /// The answer to the reading of the job, to its cancel and to the stop of the machine.
    job: AtomicU16,
    cancel: AtomicU16,
    stop: AtomicU16,
    seen: Mutex<Vec<String>>,
}

impl Server {
    fn saw(&self, line: &str) -> usize {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .filter(|l| *l == line)
            .count()
    }
}

const JOB: &str = "GET /api/v1/jobs/j1";
const CANCEL: &str = "POST /api/v1/jobs/j1/cancel";
const STOP: &str = "POST /api/v1/machines/m/stop";

fn start(job: u16, cancel: u16, stop: u16) -> (Arc<Server>, RealRun) {
    let server = Arc::new(Server::default());
    server.job.store(job, Ordering::SeqCst);
    server.cancel.store(cancel, Ordering::SeqCst);
    server.stop.store(stop, Ordering::SeqCst);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let inner = server.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { return };
            let mut request = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = s.read(&mut buf).unwrap_or(0);
                request.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&request);
                let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    let length = head
                        .lines()
                        .filter_map(|l| l.split_once(':'))
                        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    body.len() >= length
                });
                if n == 0 || whole {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&request);
            let line = text
                .lines()
                .next()
                .unwrap_or("")
                .rsplit_once(' ')
                .map_or("", |(l, _)| l)
                .to_string();
            let status = match line.as_str() {
                JOB => inner.job.load(Ordering::SeqCst),
                CANCEL => inner.cancel.load(Ordering::SeqCst),
                STOP => inner.stop.load(Ordering::SeqCst),
                l if l.ends_with("/head/status") => 404,
                _ => 200,
            };
            inner.seen.lock().unwrap().push(line.clone());
            let body = if status == 200 {
                r#"{"id":"j1","view":{},"state":"running"}"#
            } else {
                r#"{"error":"not_now"}"#
            };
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
    let run = RealRun::start_on_server(config, serde_json::json!({"kind": "drill"}), vec![], 1);
    (server, run)
}

fn until(what: &str, run: &RealRun, mut done: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !done() {
        assert!(
            t0.elapsed() < Duration::from_secs(30),
            "{what}: {:?}",
            run.state()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn an_answer_of_503_429_or_401_does_not_end_the_following() {
    for status in [503u16, 429, 401, 500] {
        let (server, run) = start(status, 200, 200);
        until("the job is read once", &run, || server.saw(JOB) >= 1);
        until("the job is read again", &run, || {
            server.saw(JOB) >= 3 || run.finished()
        });
        assert!(!run.finished(), "{status}: {:?}", run.state());
        // the server is back: the job is followed to its end
        server.job.store(200, Ordering::SeqCst);
        until("running", &run, || run.state() == RunState::Running);
    }
}

#[test]
fn a_cancel_that_is_refused_stops_the_machine_and_is_asked_again() {
    for status in [503u16, 429, 401] {
        let (server, run) = start(status, status, 200);
        until("the job is read", &run, || server.saw(JOB) >= 1);
        run.cancel();
        until("the machine is told to stop", &run, || {
            server.saw(STOP) >= 1 && server.saw(CANCEL) >= 2
        });
        assert!(!run.finished(), "{:?}", run.state());
    }
}

#[test]
fn leaving_the_screen_after_a_stop_still_delivers_it() {
    let (server, run) = start(200, 200, 200);
    until("the job is read", &run, || server.saw(JOB) >= 1);
    run.cancel();
    drop(run);
    let t0 = Instant::now();
    while server.saw(CANCEL) == 0 {
        assert!(t0.elapsed() < Duration::from_secs(10), "the stop was lost");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_stop_left_behind_is_asked_for_as_long_as_the_program_runs_and_holds_the_close() {
    // nothing takes the stop: neither the cancel nor the stop of the machine
    let (server, run) = start(200, 503, 503);
    until("the job is read", &run, || server.saw(JOB) >= 1);
    run.cancel();
    assert!(run.stop_undelivered());
    drop(run);
    // it used to give up after 120 askings, in silence
    let t0 = Instant::now();
    while server.saw(CANCEL) <= 130 {
        assert!(
            t0.elapsed() < Duration::from_secs(120),
            "given up after {} askings",
            server.saw(CANCEL)
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(eh3d_drillpro::runner::stops_undelivered() >= 1);
    let mut gate = eh3d_drillpro::textapp::CloseGate::default();
    assert!(!gate.close(eh3d_drillpro::runner::stops_undelivered()));
    // asking again leaves anyway, after the warning
    assert!(gate.close(eh3d_drillpro::runner::stops_undelivered()));
    server.cancel.store(200, Ordering::SeqCst);
}

#[test]
fn a_stop_the_server_took_no_longer_holds_the_close() {
    let (server, run) = start(200, 200, 200);
    until("the job is read", &run, || server.saw(JOB) >= 1);
    run.cancel();
    until("the stop is taken", &run, || !run.stop_undelivered());
    assert!(server.saw(CANCEL) >= 1);
}
