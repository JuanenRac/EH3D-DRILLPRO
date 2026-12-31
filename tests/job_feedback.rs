// =============================================================================
// EH3D-DRILLPRO - tests/job_feedback.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the person is told and what is refused around a job: how it ended, a file that could not be read, the tools that are not as they look,
//! the built-in machine configuration and a server whose machine is set otherwise. No machine: a port that is not there and a stand-in server.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eh3d_drillpro::app::{App, Input};
use eh3d_drillpro::classic::engine::ClassicEngine;
use eh3d_drillpro::classic::ClassicApp;
use eh3d_drillpro::config;
use eh3d_drillpro::i18n::Lang;
use eh3d_drillpro::screen::Screen;
use eh3d_drillpro::textapp::TextApp;

const HOLES: &str = "%\nT04\nX1000Y1000\nX2000Y2000\nM30\n";

fn testdata(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata")
        .join(name)
}

fn scratch(tag: &str, files: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d-feedback-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in files {
        std::fs::copy(testdata(f), dir.join(f)).unwrap();
    }
    std::fs::write(dir.join("TWO.NCD"), HOLES).unwrap();
    dir
}

const ALL: [&str; 3] = ["DRILLPRO.DCF", "DRILLPRO.FMT", "DRILLPRO.DTD"];

fn text(a: &ClassicApp) -> String {
    let mut s = Screen::default();
    a.render(&mut s);
    s.to_text()
}

/// Goes on with the job, answering what it asks, until nothing is left of it.
fn run_out(a: &mut ClassicApp) {
    for _ in 0..4000 {
        if a.engine.question().is_some() {
            a.handle(Input::Enter);
        } else if !a.tick() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn connection(a: &mut ClassicApp, dir: &Path, lines: &str) {
    let file = dir.join("machine.cfg");
    std::fs::write(&file, format!("{lines}confirm_start = off\n")).unwrap();
    let config = eh3d_drillpro::protocol::connection::load(Some(&file)).unwrap();
    a.engine.set_connection(config);
    a.set_machine_file(Some(file));
}

#[test]
fn a_job_on_a_machine_that_fails_says_so() {
    let dir = scratch("failed", &ALL);
    let mut a = ClassicApp::new(Lang::En, &dir);
    // a port that is not there: the job cannot reach any machine
    connection(&mut a, &dir, "connection = rs232\nrs232_port = COM199\n");
    a.load_file(&dir.join("TWO.NCD"));
    a.handle(Input::Char('s'));
    run_out(&mut a);
    let t = text(&a);
    assert!(t.contains("Job failed") && t.contains("Done: 0 / 2"), "{t}");
}

#[test]
fn a_file_that_cannot_be_read_is_said_while_another_stays_loaded() {
    let dir = scratch("stale", &ALL);
    std::fs::write(
        dir.join("BAD.NCD"),
        "X1000Y1000\nthis is not a drill file\n",
    )
    .unwrap();
    let mut a = ClassicApp::new(Lang::En, &dir);
    a.load_file(&dir.join("TWO.NCD"));
    a.handle(Input::Char('l'));
    for c in "bad.ncd".chars() {
        a.handle(Input::Char(c));
    }
    a.handle(Input::Enter);
    let t = text(&a);
    assert!(t.contains("Error reading"), "{t}");
    assert!(t.contains("TWO.NCD"), "{t}");
    // the first Start afterwards only says which file is loaded
    a.handle(Input::Enter);
    a.handle(Input::Char('s'));
    assert!(a.engine.job_view().is_none(), "{}", text(&a));
}

#[test]
fn a_real_machine_is_not_driven_with_the_built_in_configuration() {
    let dir = scratch("builtin", &["DRILLPRO.FMT"]);
    let mut a = ClassicApp::new(Lang::En, &dir);
    connection(&mut a, &dir, "connection = rs232\nrs232_port = COM199\n");
    a.load_file(&dir.join("TWO.NCD"));
    a.handle(Input::Char('s'));
    assert!(a.engine.job_view().is_none(), "{}", text(&a));
    let refusal = eh3d_drillpro::texts::tr(Lang::En, eh3d_drillpro::texts::Text::NoConfigFile);
    let error = a.engine.error().unwrap_or_default().to_string();
    assert_eq!(error, refusal);
}

#[test]
fn the_area_typed_in_the_form_does_not_change_the_course_of_the_machine() {
    let dir = scratch("clip", &ALL);
    let mut a = ClassicApp::new(Lang::En, &dir);
    a.load_file(&dir.join("TWO.NCD"));
    let course = a.engine.settings_mut().unwrap().clip_mm;
    a.form.clip = (100.0, 90.0);
    // leaving a field of the form takes the form into the settings
    a.handle(Input::Tab);
    a.handle(Input::Tab);
    assert_eq!(a.engine.settings_mut().unwrap().clip_mm, course);
}

#[test]
fn the_panel_of_a_board_is_forgotten_when_another_file_is_loaded() {
    let dir = scratch("panel", &ALL);
    let mut a = ClassicApp::new(Lang::En, &dir);
    a.load_file(&dir.join("TWO.NCD"));
    a.handle(Input::Char('p'));
    a.handle(Input::Enter);
    std::fs::write(dir.join("ONE.NCD"), "%\nT04\nX1000Y1000\nM30\n").unwrap();
    a.load_file(&dir.join("ONE.NCD"));
    a.handle(Input::Char('s'));
    run_out(&mut a);
    assert_eq!(a.engine.done(), 1);
}

#[test]
fn the_board_is_measured_with_the_scale_of_the_holes() {
    let dir = scratch("scale", &ALL);
    let mut a = ClassicApp::new(Lang::En, &dir);
    a.load_file(&dir.join("TWO.NCD"));
    a.engine.settings_mut().unwrap().scale = (1.0, 1.0);
    let one = a.engine.bounds().unwrap();
    a.engine.settings_mut().unwrap().scale = (2.0, 2.0);
    let two = a.engine.bounds().unwrap();
    assert!((two.2 - 2.0 * one.2).abs() < 1e-6, "{one:?} {two:?}");
}

#[test]
fn the_plan_says_what_a_tool_is_really_drilled_with() {
    let dir = scratch("tools", &["DRILLPRO.DCF", "DRILLPRO.FMT"]);
    let table = std::fs::read(testdata("DRILLPRO.DTD")).unwrap();
    let table: String = table.iter().map(|&b| b as char).collect();
    std::fs::write(
        dir.join("DRILLPRO.DTD"),
        table.replacen("04 0.5 1200 60000", "04 0.5 1200 12000", 1),
    )
    .unwrap();
    let mut a = App::new(Lang::En, &dir);
    a.load_file(&dir.join("TWO.NCD"));
    let plan = a.plan_report_with(false).unwrap().0.join("\n");
    assert!(plan.contains("12000 -> 30000"), "{plan}");
    // without a table the defaults are warned about too
    std::fs::remove_file(dir.join("DRILLPRO.DTD")).unwrap();
    let mut a = App::new(Lang::En, &dir);
    a.load_file(&dir.join("TWO.NCD"));
    let plan = a.plan_report_with(false).unwrap().0.join("\n");
    assert!(
        plan.contains('4') && plan.to_lowercase().contains("tool"),
        "{plan}"
    );
    let named: Vec<_> = a
        .tool_rows()
        .into_iter()
        .filter(|r| r.name.is_some())
        .collect();
    assert!(!named.is_empty());
    assert!(
        named.iter().all(|r| format!("{r:?}").contains("60000")),
        "{named:?}"
    );
}

#[test]
fn a_rack_that_is_approached_from_past_the_travel_is_refused() {
    let text = std::fs::read(testdata("DRILLPRO_CNCA.DCF")).unwrap();
    let text: String = text.iter().map(|&b| b as char).collect();
    let mut settings = config::parse(&text).unwrap().settings().unwrap();
    settings.rack.approach_mm = -8.0;
    assert!(eh3d_drillpro::job::job_rack(Some(&settings), 2).is_ok());
    for place in &mut settings.atc {
        place.x_mm = 3.0;
    }
    assert!(eh3d_drillpro::job::job_rack(Some(&settings), 2).is_err());
}

/// A server that keeps the requests it got: `machine` answers the question about the machine and `refusal` every job sent.
fn server(machine: String, refusal: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = seen.clone();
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
            let line = text.lines().next().unwrap_or("").to_string();
            let (status, body) = if line.starts_with("GET /api/v1/machines/m ") {
                (200, machine.clone())
            } else {
                (400, refusal.to_string())
            };
            kept.lock().unwrap().push(line);
            let _ = write!(
                s,
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (address, seen)
}

/// Sends the two holes to a stand-in server and gives the job requests it received.
fn send(tag: &str, machine: String, refusal: &'static str) -> usize {
    let dir = scratch(tag, &ALL);
    let (address, seen) = server(machine, refusal);
    let mut a = ClassicApp::new(Lang::En, &dir);
    connection(
        &mut a,
        &dir,
        &format!("connection = server\nserver_address = {address}\nserver_token = t\nserver_machine = m\n"),
    );
    a.load_file(&dir.join("TWO.NCD"));
    a.handle(Input::Char('s'));
    run_out(&mut a);
    let seen = seen.lock().unwrap();
    seen.iter().filter(|l| l.starts_with("POST ")).count()
}

fn machine_with(dcf: &str) -> String {
    format!(
        "{{\"id\":\"m\",\"dcf\":{}}}",
        serde_json::to_string(dcf).unwrap()
    )
}

fn dcf() -> String {
    let bytes = std::fs::read(testdata("DRILLPRO.DCF")).unwrap();
    bytes.iter().map(|&b| b as char).collect()
}

#[test]
fn a_job_is_not_sent_to_a_server_whose_machine_has_another_offset() {
    // nothing told about the machine there: nothing is sent either
    assert_eq!(send("server-unknown", "{}".into(), "{}"), 0);
    let other = dcf().replacen("02.50", "07.50", 1);
    assert_eq!(send("server-differs", machine_with(&other), "{}"), 0);
    // the same settings: the job goes, and a refusal that is not about an unknown field is not tried again
    assert_eq!(
        send(
            "server-same",
            machine_with(&dcf()),
            r#"{"error":"bad_rack"}"#
        ),
        1
    );
}

#[test]
fn the_launchers_and_the_sample_file_are_not_the_ones_of_the_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for launcher in ["run.bat", "run.sh"] {
        let s = std::fs::read_to_string(root.join(launcher)).unwrap();
        assert!(!s.contains("testdata"), "{launcher}");
    }
    let shipped = std::fs::read_to_string(root.join("config/DRILLPRO.DCF")).unwrap();
    let clip = config::parse(&shipped).unwrap().settings().unwrap().clip_mm;
    assert!(clip.0 <= 495.0 && clip.1 <= 325.0, "{clip:?}");
    let sample = std::fs::read(testdata("DRILLPRO_CNCA.DCF")).unwrap();
    assert!(!String::from_utf8_lossy(&sample).contains("Copyright"));
}

#[test]
fn a_round_outline_gets_its_tabs_too() {
    let circle: Vec<(f64, f64)> = (0..=72)
        .map(|i| {
            let a = f64::from(i % 72) * std::f64::consts::TAU / 72.0;
            (20.0 * a.cos(), 20.0 * a.sin())
        })
        .collect();
    let tabs = eh3d_drillpro::job::Tabs {
        per_side: 1,
        width_mm: 3.0,
        placement: eh3d_drillpro::job::TabPlacement::Even,
    };
    let pieces = eh3d_drillpro::job::cut_tabs(&circle, &tabs);
    assert_eq!(pieces.len(), 4);
    let cut: f64 = pieces
        .iter()
        .flat_map(|p| p.windows(2))
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum();
    let whole = 40.0 * std::f64::consts::PI;
    assert!((whole - cut - 12.0).abs() < 0.2, "{whole} {cut}");
}
