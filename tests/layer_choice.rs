// =============================================================================
// EH3D-DRILLPRO - tests/layer_choice.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A job with more than one drill layer (a project or a ZIP archive) asks which one to drill instead of taking the first, and the tool window shows every tool
//! of a file that uses more than fifteen. Every file is made here from invented data; no machine.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use eh3d_drillpro::app::{App, Input};
use eh3d_drillpro::classic::ClassicApp;
use eh3d_drillpro::cli::{check_args, parse_from, start_classic, Check};
use eh3d_drillpro::i18n::Lang;
use eh3d_drillpro::screen::Screen;
use eh3d_drillpro::textapp::TextApp;
use eh3d_project::manufacturing::SOURCE_BRANCH;
use eh3d_project::{BranchUpdate, NewProject, OpenOptions, Project, SaveOptions, Writer};

const BIN: &str = env!("CARGO_BIN_EXE_drillpro-plan");
const PLATED: &str = "M48\nINCH\nT1C0.0315\n%\nT1\nX1000Y1000\nX2000Y1000\nM30\n";
const LOOSE: &str = "M48\nINCH\nT1C0.0315\n%\nT1\nX3000Y3000\nM30\n";

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")
}

/// A project whose job has two drill layers.
fn project(dir: &Path) -> PathBuf {
    let path = dir.join("board.eh3d");
    let new = NewProject {
        id: "test-id".into(),
        name: "Invented board".into(),
        units: "millimetres".into(),
        origin: "bottom-left".into(),
        app: "test".into(),
        app_version: "0.1.0".into(),
    };
    Project::create(&path, &new, &SaveOptions::default()).unwrap();
    let record = br#"{"format_version":"1.0.0","layers":[
        {"path":"layers/plated.drl","kind":"drill","name":"Plated holes"},
        {"path":"layers/loose.drl","kind":"drill","name":"Loose holes"}]}"#;
    let mut update = BranchUpdate::new(SOURCE_BRANCH, "1.0", "0.1.0");
    update
        .entries
        .insert("project.json".into(), record.to_vec());
    update
        .entries
        .insert("layers/plated.drl".into(), PLATED.as_bytes().to_vec());
    update
        .entries
        .insert("layers/loose.drl".into(), LOOSE.as_bytes().to_vec());
    Project::open(&path, &OpenOptions::default())
        .unwrap()
        .save_branch(
            &Writer::for_app(SOURCE_BRANCH),
            update,
            &SaveOptions::default(),
        )
        .unwrap();
    path
}

fn text(app: &impl TextApp) -> String {
    let mut s = Screen::default();
    app.render(&mut s);
    s.to_text()
}

#[test]
fn a_project_with_two_drill_layers_asks_which_one_on_the_classic_screen() {
    let dir = tempfile::tempdir().unwrap();
    let path = project(dir.path());
    let mut a = ClassicApp::new(Lang::En, &data());
    a.load_file(&path);
    let asked = text(&a);
    assert!(
        asked.contains("Choose the drill layer")
            && asked.contains("plated.drl")
            && asked.contains("loose.drl"),
        "{asked}"
    );
    a.handle(Input::Down);
    a.handle(Input::Enter);
    let t = text(&a);
    assert!(t.contains("LOOSE.DRL") && t.contains("layer 2 of 2"), "{t}");
}

#[test]
fn the_menu_screens_ask_for_the_layer_and_can_be_left_without_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = project(dir.path());
    let own = dir.path().join("own.ncd");
    std::fs::write(&own, PLATED).unwrap();
    let mut a = App::new(Lang::En, &data());
    a.load_file(&own);
    a.load_file(&path);
    assert!(text(&a).contains("Choose the drill layer"), "{}", text(&a));
    a.handle(Input::Esc);
    let t = text(&a);
    assert!(
        t.contains("own.ncd") && !t.contains("Choose the drill layer"),
        "{t}"
    );
}

#[test]
fn the_question_is_asked_in_the_eight_languages() {
    let dir = tempfile::tempdir().unwrap();
    let path = project(dir.path());
    let mut seen = Vec::new();
    for lang in Lang::ALL {
        let mut a = App::new(lang, &data());
        a.load_file(&path);
        let t = text(&a);
        assert!(t.contains("loose.drl"), "{lang:?}: {t}");
        seen.push(t);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), Lang::ALL.len());
}

#[test]
fn the_end_of_a_job_names_the_layers_it_did_not_drill() {
    let dir = tempfile::tempdir().unwrap();
    let path = project(dir.path());
    let mut a = ClassicApp::new(Lang::En, &data());
    // a port that is not there: the job ends as failed without any machine
    let file = dir.path().join("machine.cfg");
    std::fs::write(
        &file,
        "connection = rs232\nrs232_port = COM199\nconfirm_start = off\n",
    )
    .unwrap();
    let config = eh3d_drillpro::protocol::connection::load(Some(&file)).unwrap();
    eh3d_drillpro::classic::engine::ClassicEngine::set_connection(&mut a.engine, config);
    a.load_file(&path);
    a.handle(Input::Enter);
    a.handle(Input::Char('s'));
    for _ in 0..4000 {
        if !a.tick() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let t = text(&a);
    assert!(t.contains("Job failed") && t.contains("loose.drl"), "{t}");
}

#[test]
fn the_window_takes_the_layer_from_the_command_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = project(dir.path());
    let args = [
        path.to_string_lossy().into_owned(),
        "--layer".into(),
        "loose.drl".into(),
        "--data".into(),
        data().to_string_lossy().into_owned(),
        "--lang".into(),
        "en".into(),
    ];
    assert_eq!(check_args(&args), Check::Run);
    let o = parse_from(args, "eh3d-drillpro-test.lang", "DRILLPRO.DCF");
    let a = start_classic(App::new(o.lang, &o.data), &o);
    let t = text(&a);
    assert!(
        t.contains("LOOSE.DRL") && !t.contains("Choose the drill layer"),
        "{t}"
    );
}

#[test]
fn the_plan_of_a_project_does_not_take_a_layer_by_itself() {
    let dir = tempfile::tempdir().unwrap();
    let path = project(dir.path());
    let run = |layer: &[&str]| {
        Command::new(BIN)
            .arg(&path)
            .args(layer)
            .arg("--data")
            .arg(data())
            .output()
            .expect("the program runs")
    };
    let asked = run(&[]);
    let said = String::from_utf8_lossy(&asked.stderr).into_owned();
    assert!(
        !asked.status.success() && said.contains("--layer") && said.contains("loose.drl"),
        "{said}"
    );
    let chosen = run(&["--layer", "loose.drl"]);
    assert!(
        chosen.status.success(),
        "{}",
        String::from_utf8_lossy(&chosen.stderr)
    );
}

#[test]
fn an_archive_with_two_drill_files_asks_which_one() {
    let dir = tempfile::tempdir().unwrap();
    let zip_path = dir.path().join("JOB.ZIP");
    let mut w = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    for (name, body) in [("FIRST.NCD", PLATED), ("SECOND.NCD", LOOSE)] {
        w.start_file(name, o).unwrap();
        w.write_all(body.as_bytes()).unwrap();
    }
    w.finish().unwrap();
    let mut a = ClassicApp::new(Lang::En, &data());
    a.load_zip(&zip_path);
    let asked = text(&a);
    assert!(
        asked.contains("FIRST.NCD") && asked.contains("SECOND.NCD"),
        "{asked}"
    );
    a.handle(Input::Down);
    a.handle(Input::Enter);
    let t = text(&a);
    assert!(
        t.contains("SECOND.NCD") && t.contains("layer 2 of 2"),
        "{t}"
    );
}

#[test]
fn the_tool_window_shows_every_tool_of_a_file_with_more_than_fifteen() {
    let dir = tempfile::tempdir().unwrap();
    let mut body = String::from("%\n");
    for n in 1..=17 {
        body.push_str(&format!("T{n:02}\nX{n}000Y1000\n"));
    }
    body.push_str("M30\n");
    let file = dir.path().join("many.ncd");
    std::fs::write(&file, body).unwrap();
    let mut a = ClassicApp::new(Lang::En, &data());
    a.load_file(&file);
    a.handle(Input::Char('t'));
    let first = text(&a);
    assert!(first.contains("1/2"), "{first}");
    a.handle(Input::PageDown);
    let second = text(&a);
    assert!(second.contains("2/2") && second.contains("17"), "{second}");
}
