// =============================================================================
// EH3D-DRILLPRO - tests/exit_codes.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The exit codes of `drillpro-plan` follow the convention of the suite: 0 when the run went well, 1 when a check was not passed or the work could not be done, 2 when the command line
//! was used wrongly. Which check failed is said in the message and never in the code.

use std::path::{Path, PathBuf};
use std::process::Command;

fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")
}

fn job(name: &str, body: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, body).unwrap();
    path.to_str().unwrap().to_string()
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let data = testdata();
    let o = Command::new(env!("CARGO_BIN_EXE_drillpro-plan"))
        .args(args)
        .args(["--data", data.to_str().unwrap()])
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_plan_that_goes_well_ends_with_0() {
    // the help of a command is asked for with --help or -h after it, and that is not a wrong use
    for flag in ["--help", "-h"] {
        let help = std::process::Command::new(env!("CARGO_BIN_EXE_drillpro-plan"))
            .args(["project", flag])
            .output()
            .expect("the program runs");
        assert_eq!(help.status.code(), Some(0), "project {flag}");
        assert!(!help.stdout.is_empty(), "project {flag}");
    }
    let file = job("exit_codes_good.ncd", "%\nT01\nX1000Y1000\nM30\n");
    let (code, _, err) = run(&[&file, "--check"]);
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn a_checked_plan_that_leaves_holes_out_ends_with_1() {
    // the holes outside the working area never reach the plan: a board with holes left out is not the board of the file
    let far = job(
        "exit_codes_far.ncd",
        "%
T01
X30000Y30000
M30
",
    );
    let (code, out, err) = run(&[&far, "--check"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(out.contains("left out: 1"), "{out}");
    let (code, out, err) = run(&[&far]);
    assert_eq!(
        code,
        Some(0),
        "without --check the plan is only said: {out}{err}"
    );
}

#[test]
fn a_file_that_is_not_there_is_a_failure_of_the_work_not_a_wrong_use() {
    let (code, _, err) = run(&["no_such_file_for_the_exit_codes.ncd"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.starts_with("error:"), "{err}");
}

#[test]
fn a_wrong_use_ends_with_2_and_the_message_says_what_is_wrong() {
    let file = job("exit_codes_use.ncd", "%\nT01\nX1000Y1000\nM30\n");
    for (args, word) in [
        (vec![file.as_str(), "--nothing-like-this"], "unknown option"),
        (vec![file.as_str(), "--lang", "xx"], "--lang"),
        (vec![file.as_str(), "--sort", "diagonal"], "--sort"),
        (vec![file.as_str(), "--from", "many"], "--from"),
        (vec![file.as_str(), "--skip-tool"], "needs a value"),
        (
            vec![file.as_str(), "--drill-format", "nope"],
            "--drill-format",
        ),
        (vec![], "usage:"),
        (vec![file.as_str(), "--layer", "a.drl"], "usage:"),
        (vec!["project", "frobnicate", "x.eh3d"], "usage:"),
        (vec!["project", "info"], "usage:"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(err.contains(word), "{args:?}: {err}");
    }
}

#[test]
fn a_project_that_cannot_be_read_is_a_failure_of_the_work() {
    let (code, _, err) = run(&["project", "info", "no_such_project_for_the_exit_codes.eh3d"]);
    assert_eq!(code, Some(1), "{err}");
}

fn options_with_machine_file(name: &str, body: Option<&str>) -> eh3d_drillpro::cli::Options {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if let Some(body) = body {
        std::fs::write(&path, body).unwrap();
    }
    eh3d_drillpro::cli::parse_from(
        [
            "--connection".to_string(),
            path.to_str().unwrap().to_string(),
        ],
        "exit-codes-test.lang",
        "DRILLPRO.DCF",
    )
}

#[test]
fn the_fleet_and_the_server_status_end_with_1_when_the_machine_file_cannot_be_read() {
    let o = options_with_machine_file("exit_codes_missing.cfg", None);
    assert_eq!(eh3d_drillpro::cli::print_fleet(&o), 1);
    assert_eq!(eh3d_drillpro::cli::print_server_status(&o), 1);
}

#[test]
fn the_fleet_and_the_server_status_end_with_2_when_the_option_makes_no_sense_for_the_file() {
    let o = options_with_machine_file("exit_codes_demo.cfg", Some("connection = demo\n"));
    assert_eq!(eh3d_drillpro::cli::print_fleet(&o), 2);
    assert_eq!(eh3d_drillpro::cli::print_server_status(&o), 2);
}

#[test]
fn the_former_codes_2_and_3_are_not_used_for_a_check_that_is_not_passed() {
    let far = job("exit_codes_former.ncd", "%\nT01\nX30000Y30000\nM30\n");
    let (code, _, _) = run(&[&far, "--check"]);
    assert_ne!(code, Some(3));
    assert_ne!(code, Some(2));
}

#[cfg(feature = "console")]
#[test]
fn the_console_program_answers_help_with_0_and_a_wrong_use_with_2() {
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_drillpro-console"))
            .args(args)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    for flag in ["--help", "-h"] {
        let (code, out, err) = run(&[flag]);
        assert_eq!(code, Some(0), "{flag}: {err}");
        assert!(out.starts_with("usage: drillpro-console "), "{out}");
    }
    for (args, word) in [
        (vec!["--nothing-like-this"], "unknown option"),
        (vec!["-x"], "unknown option"),
        (vec!["--data"], "needs a value"),
        (vec!["--lang", "xx"], "--lang"),
        (vec!["A.NCD", "B.NCD"], "only one file"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(
            err.contains(word) && err.contains("usage:"),
            "{args:?}: {err}"
        );
    }
}

#[cfg(feature = "gui")]
#[test]
fn the_gui_program_answers_help_with_0_and_a_wrong_use_with_2() {
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_drillpro"))
            .args(args)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    for flag in ["--help", "-h"] {
        let (code, out, err) = run(&[flag]);
        assert_eq!(code, Some(0), "{flag}: {err}");
        assert!(out.starts_with("usage: drillpro "), "{out}");
    }
    for (args, word) in [
        (vec!["--nothing-like-this"], "unknown option"),
        (vec!["-x"], "unknown option"),
        (vec!["--data"], "needs a value"),
        (vec!["--lang", "xx"], "--lang"),
        (vec!["A.NCD", "B.NCD"], "only one file"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(
            err.contains(word) && err.contains("usage:"),
            "{args:?}: {err}"
        );
    }
}
