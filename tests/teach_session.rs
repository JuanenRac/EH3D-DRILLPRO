// =============================================================================
// EH3D-DRILLPRO - tests/teach_session.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The machine moved by hand (the Offset Teach window): it homes, follows the jogs and homes again, here on the built-in simulator.

use std::time::{Duration, Instant};

use eh3d_drillpro::protocol::connection::ConnectionConfig;
use eh3d_drillpro::runner::{TeachSession, TeachState};

fn wait_for(s: &TeachSession, want: TeachState) {
    let t0 = Instant::now();
    while s.state() != want {
        assert!(
            t0.elapsed() < Duration::from_secs(120),
            "stuck at {:?}, wanted {want:?}",
            s.state()
        );
        if let TeachState::Failed(e) = s.state() {
            panic!("the session failed: {e}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_session_homes_follows_the_jogs_and_homes_again() {
    let jm = eh3d_drillpro::job::job_machine(
        None,
        eh3d_drillpro::protocol::motion::Geometry::default(),
        &ConnectionConfig::default(),
        1.6,
    );
    // the simulator has no home line: the searches are sent in full
    let config = ConnectionConfig {
        home_signal: false,
        ..ConnectionConfig::default()
    };
    let s = TeachSession::start(config, jm);
    assert_eq!(s.state(), TeachState::Homing);
    wait_for(&s, TeachState::Ready);
    s.jog(2.54, 1.27, 0.0);
    s.jog(0.0, 0.0, 0.5);
    s.end();
    wait_for(&s, TeachState::Finished);
}

#[test]
fn a_jog_outside_the_reach_or_after_the_session_is_dropped_never_hangs() {
    let jm = eh3d_drillpro::job::job_machine(
        None,
        eh3d_drillpro::protocol::motion::Geometry::default(),
        &ConnectionConfig::default(),
        1.6,
    );
    let config = ConnectionConfig {
        home_signal: false,
        ..ConnectionConfig::default()
    };
    let s = TeachSession::start_within(config, jm, (10.0, 10.0));
    wait_for(&s, TeachState::Ready);
    // far beyond the 10 mm of reach and below home: both are cut to the table
    s.jog(500.0, -500.0, 0.0);
    s.jog(-500.0, 500.0, 0.0);
    s.end();
    wait_for(&s, TeachState::Finished);
}

#[test]
fn the_head_of_a_hand_session_never_goes_below_the_depth_of_the_machine_or_above_home() {
    use eh3d_drillpro::runner::teach_target;
    let reach = (100.0, 80.0);
    // Z is downwards: a jog far below stops at the ceiling, one far above stops at home
    let (_, z) = teach_target((0.0, 0.0), 0.0, (0.0, 0.0, 1.0e9), reach, 37.3);
    assert_eq!(z, 37.3);
    let (_, z) = teach_target((0.0, 0.0), 10.0, (0.0, 0.0, -50.0), reach, 37.3);
    assert_eq!(z, 0.0);
    // inside the travel nothing is cut
    let (to, z) = teach_target((10.0, 20.0), 5.0, (1.5, -2.5, 3.0), reach, 37.3);
    assert_eq!((to, z), ((11.5, 17.5), 8.0));
    // X and Y stay on the table
    let (to, _) = teach_target((90.0, 70.0), 0.0, (50.0, 50.0, 0.0), reach, 37.3);
    assert_eq!(to, (100.0, 80.0));
    let (to, _) = teach_target((5.0, 5.0), 0.0, (-50.0, -50.0, 0.0), reach, 37.3);
    assert_eq!(to, (0.0, 0.0));
    // a number that is not finite leaves the head where it is
    let (to, z) = teach_target(
        (5.0, 6.0),
        7.0,
        (f64::NAN, f64::INFINITY, f64::NEG_INFINITY),
        reach,
        37.3,
    );
    assert_eq!((to, z), ((5.0, 6.0), 7.0));
    // no ceiling that is not a number lets the head down
    let (_, z) = teach_target((0.0, 0.0), 0.0, (0.0, 0.0, 5.0), reach, f64::NAN);
    assert_eq!(z, 0.0);
}

#[test]
fn a_session_started_without_a_reach_keeps_a_finite_one_and_a_deep_jog_still_finishes() {
    use eh3d_drillpro::runner::TEACH_DEFAULT_REACH_MM;
    assert!(TEACH_DEFAULT_REACH_MM.0.is_finite() && TEACH_DEFAULT_REACH_MM.1.is_finite());
    let jm = eh3d_drillpro::job::job_machine(
        None,
        eh3d_drillpro::protocol::motion::Geometry::default(),
        &ConnectionConfig::default(),
        1.6,
    );
    let config = ConnectionConfig {
        home_signal: false,
        ..ConnectionConfig::default()
    };
    let s = TeachSession::start(config, jm);
    wait_for(&s, TeachState::Ready);
    // a jog of a metre down and across is cut to the machine, and the session still comes home
    s.jog(1000.0, 1000.0, 1000.0);
    s.end();
    wait_for(&s, TeachState::Finished);
}
