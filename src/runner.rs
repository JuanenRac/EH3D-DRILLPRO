// =============================================================================
// EH3D-DRILLPRO - src/runner.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Runs a planned job on the machine chosen in the connection file, on its own thread, so the screen keeps
//! drawing and the Escape key keeps working while the machine moves. Shared by DRILLPRO and ROUTEPRO.
//!
//! The thread opens the link, does the handshake, arms the machine (choosing a real connection in the connection
//! file is the operator's statement that the machine is ready to move), runs the items and reports its state. A dialog
//! for the operator (tool change, spindle start) waits here until [`RealRun::confirm`]; [`RealRun::cancel`] stops the
//! machine with the drivers off.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::protocol::connection::ConnectionConfig;
use crate::protocol::execute::{run_items, run_items_resting, Hooks, Outcome, Rest};
use crate::protocol::job::{Item, JobBuilder, JobMachine, Pause};
use crate::protocol::motion::{rapid_xy, z_move};
use crate::protocol::safety::{Machine, MachineError, Verified};
use crate::server_link::path_segment;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    /// Opening the link and shaking hands with the control unit.
    Connecting,
    Running,
    /// A dialog for the operator; [`RealRun::confirm`] continues.
    WaitPause(Pause),
    /// Paused by the operator with the head clear of the work; [`RealRun::resume`] goes on.
    Paused {
        spindle_stopped: bool,
    },
    /// The spindle was started again after a pause; [`RealRun::confirm`] lets the head move.
    SpindleRestarted,
    Done,
    /// Stopped by the operator.
    Cancelled,
    /// The link or the machine failed; the machine was stopped. The text says why (in English).
    Failed(String),
}

impl RunState {
    pub fn finished(&self) -> bool {
        matches!(
            self,
            RunState::Done | RunState::Cancelled | RunState::Failed(_)
        )
    }
}

/// What the server says of a job beyond its state: the excesses of the spindle it cut (or would have refused) and the node of the drill head, when the machine has one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerNotes {
    /// One short text per excess, for example `T1 60000>24000 rpm`.
    pub spindle_warnings: Vec<String>,
    /// The turns of the spindle and the temperature the node of the head reports.
    pub head_rpm: Option<f64>,
    pub head_temp_c: Option<f64>,
    /// The job asked the server to chain the tool changes and the server did not (an older one): every tool went back to its place.
    pub chain_dropped: bool,
    /// The warnings of the server about the request (`view.warnings`): the fields it did not know, the version it read the request as, the tool changer it left
    /// out and the course the work goes past.
    pub warnings: Vec<crate::work_contract::AnswerWarning>,
    /// Why the server has not answered the last readings of the job (none while it answers). The job may still be running.
    pub link_trouble: Option<String>,
}

impl ServerNotes {
    /// The excesses of the spindle in one line, or `None` when there are none.
    pub fn spindle_line(&self) -> Option<String> {
        (!self.spindle_warnings.is_empty()).then(|| self.spindle_warnings.join("; "))
    }

    /// What the head reports, in one line (`18000 rpm  35.2 °C`), or `None` while it has said nothing.
    pub fn head_line(&self) -> Option<String> {
        match (self.head_rpm, self.head_temp_c) {
            (None, None) => None,
            (rpm, temp) => Some(
                [
                    rpm.map(|r| format!("{r:.0} rpm")),
                    temp.map(|t| format!("{t:.1} \u{b0}C")),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("  "),
            ),
        }
    }
}

/// The excesses of the spindle a job's view lists (`spindle_warnings`), each as a short text.
pub fn spindle_notes(view: &serde_json::Value) -> Vec<String> {
    view["spindle_warnings"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|w| {
                    let (tool, value, limit) = (
                        w["tool"].as_u64().unwrap_or(0),
                        w["value"].as_u64().unwrap_or(0),
                        w["limit"].as_u64().unwrap_or(0),
                    );
                    let (sign, unit) = match w["code"].as_str().unwrap_or("") {
                        "rpm_above_max" => (">", "rpm"),
                        "rpm_below_min" => ("<", "rpm"),
                        _ => (">", "mm/min"),
                    };
                    format!("T{tool} {value}{sign}{limit} {unit}")
                })
                .collect()
        })
        .unwrap_or_default()
}

struct Shared {
    notes: Mutex<ServerNotes>,
    state: Mutex<RunState>,
    next: AtomicUsize,
    total: AtomicUsize,
    cancel: AtomicBool,
    confirmed: AtomicBool,
    /// The operator asked for a pause that has not happened yet.
    pause_asked: AtomicBool,
    /// A job on the server: the identifier of the question it asks now (`pause.question`; none from a server of an earlier version).
    asked: Mutex<Option<String>>,
    /// The identifier of the question the operator answered, until it is sent.
    answering: Mutex<Option<String>>,
    /// A job on the server goes on when this program closes; only the following of it ends.
    stop_following: AtomicBool,
    /// A stop was asked for a job on the server and the server has not taken it: it is counted in [`UNDELIVERED`].
    undelivered: AtomicBool,
}

/// The stops for jobs on the server that the server has not taken yet, of every run of this program.
static UNDELIVERED: AtomicUsize = AtomicUsize::new(0);

/// How many stops are still on their way to the server. While it is not zero the program must not be closed as if the machine were stopped: the
/// thread that delivers them ends with the program.
pub fn stops_undelivered() -> usize {
    UNDELIVERED.load(Ordering::SeqCst)
}

impl Shared {
    fn stop_wanted(&self) {
        if !self.undelivered.swap(true, Ordering::SeqCst) {
            UNDELIVERED.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// The server took the stop, or there is no job left to stop.
    fn stop_settled(&self) {
        if self.undelivered.swap(false, Ordering::SeqCst) {
            UNDELIVERED.fetch_sub(1, Ordering::SeqCst);
        }
    }

    fn set(&self, s: RunState) {
        if let Ok(mut g) = self.state.lock() {
            *g = s;
        }
    }
}

/// A run or a hand session that may still be moving a machine, as seen by [`stop_for_exit`].
enum Live {
    Run {
        shared: Weak<Shared>,
        on_server: bool,
    },
    Hand {
        state: Weak<Mutex<TeachState>>,
        cancel: Weak<AtomicBool>,
    },
}

impl Live {
    fn gone(&self) -> bool {
        match self {
            Live::Run { shared, .. } => shared.strong_count() == 0,
            Live::Hand { state, .. } => state.strong_count() == 0,
        }
    }

    /// Asks for the stop that ending the program asks for; true when there is nothing left to wait for.
    fn ask_stop(&self) -> bool {
        match self {
            Live::Run { shared, on_server } => {
                let Some(shared) = shared.upgrade() else {
                    return true;
                };
                if *on_server {
                    // the job goes on at the server by design: only a stop already asked for has to get there
                    return !shared.undelivered.load(Ordering::SeqCst);
                }
                shared.cancel.store(true, Ordering::SeqCst);
                shared.state.lock().map_or(true, |s| s.finished())
            }
            Live::Hand { state, cancel } => {
                let (Some(state), Some(cancel)) = (state.upgrade(), cancel.upgrade()) else {
                    return true;
                };
                cancel.store(true, Ordering::SeqCst);
                state.lock().map_or(true, |s| {
                    matches!(*s, TeachState::Finished | TeachState::Failed(_))
                })
            }
        }
    }
}

static LIVE: Mutex<Vec<Live>> = Mutex::new(Vec::new());

fn remember(live: Live) {
    let mut all = LIVE.lock().unwrap_or_else(PoisonError::into_inner);
    all.retain(|l| !l.gone());
    all.push(live);
}

/// For the moment before the program ends (a signal, a closed console, the end of a front end): stops every job and hand session that runs on a
/// machine of this computer and waits, at most `limit`, for those and for the stops already asked of the server. Returns whether all of it was done
/// in time. A job on the server with no stop asked for is left running there.
pub fn stop_for_exit(limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        let mut done = true;
        for live in LIVE.lock().unwrap_or_else(PoisonError::into_inner).iter() {
            // every one is asked, whatever the ones before answer
            done &= live.ask_stop();
        }
        if done || Instant::now() >= deadline {
            return done;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// Says on the error output why a run that the program cut short failed (a stop that did not leave is there): nobody else will see it.
fn tell_on_the_way_out(why: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{why}");
}

/// Stops the machine after a panic in the thread that moves it and says what happened.
fn stopped_after_panic<T: crate::protocol::Transport>(
    machine: &mut Machine<T>,
    payload: &(dyn std::any::Any + Send),
) -> String {
    machine.emergency_stop();
    let panic = format!("internal error: {}", crate::crash::text_of(payload));
    match machine.stop_failure() {
        None => panic,
        Some(why) => MachineError::StopNotConfirmed(format!("{panic}; {why}")).to_string(),
    }
}

struct WorkerHooks(Arc<Shared>);

impl WorkerHooks {
    /// Shows `state` until the operator confirms (true) or cancels (false).
    fn wait_for_operator(&mut self, state: RunState, idle: &mut dyn FnMut()) -> bool {
        self.0.confirmed.store(false, Ordering::SeqCst);
        self.0.set(state);
        loop {
            if self.0.cancel.load(Ordering::SeqCst) {
                return false;
            }
            if self.0.confirmed.swap(false, Ordering::SeqCst) {
                self.0.set(RunState::Running);
                return true;
            }
            idle();
            thread::sleep(Duration::from_millis(30));
        }
    }
}

impl Hooks for WorkerHooks {
    fn pause(&mut self, pause: Pause) -> bool {
        self.pause_waiting(pause, &mut || {})
    }

    fn pause_waiting(&mut self, pause: Pause, idle: &mut dyn FnMut()) -> bool {
        self.wait_for_operator(RunState::WaitPause(pause), idle)
    }

    fn pause_requested(&mut self) -> bool {
        self.0.pause_asked.swap(false, Ordering::SeqCst)
    }

    fn rest(&mut self, rest: Rest, idle: &mut dyn FnMut()) -> bool {
        let state = match rest {
            Rest::Paused { spindle_stopped } => RunState::Paused { spindle_stopped },
            Rest::SpindleUp => RunState::SpindleRestarted,
        };
        self.wait_for_operator(state, idle)
    }

    fn progress(&mut self, next: usize, total: usize) {
        self.0.next.store(next, Ordering::SeqCst);
        self.0.total.store(total, Ordering::SeqCst);
    }

    fn cancelled(&mut self) -> bool {
        self.0.cancel.load(Ordering::SeqCst)
    }
}

pub struct RealRun {
    shared: Arc<Shared>,
    handle: Option<JoinHandle<()>>,
    /// True for a job on the server, which does not stop when this program does.
    on_server: bool,
}

/// Runs `f` and turns a panic into an error that says so, so the state of a run never stays `Running` when the thread of the work dies.
pub fn caught<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .unwrap_or_else(|p| Err(format!("internal error: {}", crate::crash::text_of(&*p))))
}

impl RealRun {
    /// Starts the job on the machine of `config`. Returns at once; follow it with [`RealRun::state`].
    pub fn start(config: ConnectionConfig, items: Vec<Item>) -> Self {
        Self::start_job(config, items, Vec::new(), None)
    }

    /// [`RealRun::start`] that the operator can pause after any of the items of `safe` (the item that ends each hole or path) and that writes the job
    /// in the record of the data folder (see [`crate::runlog`]).
    pub fn start_job(
        config: ConnectionConfig,
        items: Vec<Item>,
        safe: Vec<usize>,
        record: Option<crate::runlog::Record>,
    ) -> Self {
        let shared = Arc::new(Shared {
            notes: Mutex::new(ServerNotes::default()),
            state: Mutex::new(RunState::Connecting),
            next: AtomicUsize::new(0),
            total: AtomicUsize::new(items.len()),
            cancel: AtomicBool::new(false),
            confirmed: AtomicBool::new(false),
            pause_asked: AtomicBool::new(false),
            asked: Mutex::new(None),
            answering: Mutex::new(None),
            stop_following: AtomicBool::new(false),
            undelivered: AtomicBool::new(false),
        });
        let worker = shared.clone();
        let handle = thread::spawn(move || {
            let open = record.map(|r| r.begin(&config.describe()));
            let result = caught(|| -> Result<Outcome, String> {
                let link = config
                    .open()
                    .map_err(|e| format!("{}: {e}", config.describe()))?;
                let mut machine = Machine::new(link);
                machine.set_pacing(config.pacing());
                machine.set_tuning(config.tuning);
                machine.set_home_signal(config.home_signal);
                machine.connect().map_err(|e| format!("connecting: {e}"))?;
                machine
                    .arm(Verified::all())
                    .map_err(|e| format!("arming the machine: {e}"))?;
                worker.set(RunState::Running);
                let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    run_items_resting(
                        &mut machine,
                        &items,
                        &safe,
                        &mut WorkerHooks(worker.clone()),
                    )
                }));
                match ran {
                    Ok(r) => r.map_err(|e| format!("running the job: {e}")),
                    // the machine is stopped before the run is said to have failed
                    Err(p) => Err(stopped_after_panic(&mut machine, &*p)),
                }
            });
            if let Some(open) = open {
                let (item, total) = (
                    worker.next.load(Ordering::SeqCst),
                    worker.total.load(Ordering::SeqCst),
                );
                match &result {
                    Ok(Outcome::Completed) => open.end("done", item, total, None),
                    Ok(Outcome::Cancelled) => open.end("cancelled", item, total, None),
                    Err(why) => open.end("failed", item, total, Some(why)),
                }
            }
            worker.set(match result {
                Ok(Outcome::Completed) => RunState::Done,
                Ok(Outcome::Cancelled) => RunState::Cancelled,
                Err(e) => RunState::Failed(e),
            });
        });
        remember(Live::Run {
            shared: Arc::downgrade(&shared),
            on_server: false,
        });
        RealRun {
            shared,
            handle: Some(handle),
            on_server: false,
        }
    }

    /// Sends the job to the EH3D server (`connection = server`), has it started on the machine of the connection and follows it. `request` is
    /// the job as the server's interface takes it; `hole_ends` and `items_total` are the program's own plan of the same job, used to tell where
    /// the run has got to in the program's terms. The dialogs of the job come here as [`RunState::WaitPause`], [`RealRun::confirm`] answers
    /// them and [`RealRun::cancel`] stops the job on the server. Closing the program does not stop the job.
    pub fn start_on_server(
        config: ConnectionConfig,
        request: serde_json::Value,
        hole_ends: Vec<usize>,
        items_total: usize,
    ) -> Self {
        Self::follow_new(config, request, hole_ends, items_total, None)
    }

    /// [`RealRun::start_on_server`] that first compares `setup` with the machine of the server and sends nothing when they differ.
    pub fn start_on_server_checked(
        config: ConnectionConfig,
        request: serde_json::Value,
        hole_ends: Vec<usize>,
        items_total: usize,
        setup: crate::server_link::Setup,
    ) -> Self {
        Self::follow_new(config, request, hole_ends, items_total, Some(setup))
    }

    fn follow_new(
        config: ConnectionConfig,
        request: serde_json::Value,
        hole_ends: Vec<usize>,
        items_total: usize,
        setup: Option<crate::server_link::Setup>,
    ) -> Self {
        let shared = Arc::new(Shared {
            notes: Mutex::new(ServerNotes::default()),
            state: Mutex::new(RunState::Connecting),
            next: AtomicUsize::new(0),
            total: AtomicUsize::new(items_total),
            cancel: AtomicBool::new(false),
            confirmed: AtomicBool::new(false),
            pause_asked: AtomicBool::new(false),
            asked: Mutex::new(None),
            answering: Mutex::new(None),
            stop_following: AtomicBool::new(false),
            undelivered: AtomicBool::new(false),
        });
        let worker = shared.clone();
        let handle = thread::spawn(move || {
            let result = caught(|| {
                if let Some(setup) = setup {
                    check_server_setup(&config, &setup)?;
                }
                follow_on_server(&config, &request, &hole_ends, items_total, &worker)
            });
            if let Err(why) = result {
                worker.set(RunState::Failed(why));
            }
            // the following is over: the job ended, the server has not got it any more or it never started
            worker.stop_settled();
        });
        remember(Live::Run {
            shared: Arc::downgrade(&shared),
            on_server: true,
        });
        RealRun {
            shared,
            handle: Some(handle),
            on_server: true,
        }
    }

    pub fn state(&self) -> RunState {
        self.shared
            .state
            .lock()
            .map(|g| g.clone())
            .unwrap_or(RunState::Failed("internal error".into()))
    }

    /// What the server said of the job besides its state (empty for a job that runs on a machine of this computer).
    pub fn server_notes(&self) -> ServerNotes {
        self.shared
            .notes
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    /// Index of the item being run and the number of items.
    pub fn progress(&self) -> (usize, usize) {
        (
            self.shared.next.load(Ordering::SeqCst),
            self.shared.total.load(Ordering::SeqCst),
        )
    }

    /// The operator answered the dialog.
    pub fn confirm(&self) {
        // the question on the screen now is the one this answers, whatever the job asks when the answer is sent
        if let (Ok(asked), Ok(mut answering)) =
            (self.shared.asked.lock(), self.shared.answering.lock())
        {
            answering.clone_from(&asked);
        }
        self.shared.confirmed.store(true, Ordering::SeqCst);
    }

    /// Asks for a pause: the job holds at the next end of a hole or path, with the head clear of the work. A job on the server cannot be paused from here.
    pub fn pause(&self) {
        if !self.on_server && !self.finished() {
            self.shared.pause_asked.store(true, Ordering::SeqCst);
        }
    }

    /// Takes back a pause that has not happened yet, or goes on from one that has.
    pub fn resume(&self) {
        self.shared.pause_asked.store(false, Ordering::SeqCst);
        if matches!(self.state(), RunState::Paused { .. }) {
            self.confirm();
        }
    }

    /// True from [`RealRun::pause`] until the machine holds (or the pause is taken back).
    pub fn pause_pending(&self) -> bool {
        self.shared.pause_asked.load(Ordering::SeqCst)
    }

    /// Whether this job can be paused at all.
    pub fn can_pause(&self) -> bool {
        !self.on_server && !self.finished()
    }

    /// The line for the screen while the server does not answer: what is going on and what Esc does now.
    pub fn link_line(&self, lang: crate::i18n::Lang) -> Option<&'static str> {
        use crate::texts::{tr, Text};
        if self.finished() || self.server_notes().link_trouble.is_none() {
            return None;
        }
        let text = if self.stop_asked() {
            Text::ServerSilentLeave
        } else {
            Text::ServerSilent
        };
        Some(tr(lang, text))
    }

    /// Whether this job runs on the server.
    pub fn on_server(&self) -> bool {
        self.on_server
    }

    /// Whether a stop has been asked for.
    pub fn stop_asked(&self) -> bool {
        self.shared.cancel.load(Ordering::SeqCst)
    }

    /// Whether a stop may be left to be delivered by itself: it was asked and the server has not answered, so the screen may be left.
    pub fn may_leave(&self) -> bool {
        self.finished() || (self.stop_asked() && self.server_notes().link_trouble.is_some())
    }

    /// Stops the machine (drivers off). The state becomes `Cancelled` once it has stopped.
    pub fn cancel(&self) {
        let on_the_way = self.on_server && !self.finished();
        if on_the_way {
            self.shared.stop_wanted();
        }
        self.shared.cancel.store(true, Ordering::SeqCst);
        // it may have ended meanwhile, with nothing left to settle it
        if on_the_way && self.finished() {
            self.shared.stop_settled();
        }
    }

    /// Whether the stop of this job is still on its way to the server.
    pub fn stop_undelivered(&self) -> bool {
        self.shared.undelivered.load(Ordering::SeqCst)
    }

    pub fn finished(&self) -> bool {
        self.state().finished()
    }
}

impl Drop for RealRun {
    fn drop(&mut self) {
        let cut_short = !self.on_server && !self.finished();
        if self.on_server {
            self.shared.stop_following.store(true, Ordering::SeqCst);
        } else {
            self.shared.cancel.store(true, Ordering::SeqCst);
        }
        if let Some(h) = self.handle.take() {
            // a stop for the server that is not delivered yet is not waited for for ever: the thread goes on asking by itself
            if self.on_server && self.shared.cancel.load(Ordering::SeqCst) {
                let limit = std::time::Instant::now() + STOP_WAIT;
                while !h.is_finished() {
                    if std::time::Instant::now() >= limit {
                        return;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
            }
            let _ = h.join();
        }
        if let (true, RunState::Failed(why)) = (cut_short, self.state()) {
            tell_on_the_way_out(&why);
        }
    }
}

/// How long leaving a job waits for its stop to reach the server.
const STOP_WAIT: Duration = Duration::from_secs(2);

/// The program's step in its own plan that matches what the server reports: for a drilling job the end of the last hole done, for any job
/// the same fraction of the items.
fn local_step(job: &serde_json::Value, hole_ends: &[usize], items_total: usize) -> usize {
    let holes_done = job["holes_done"].as_u64().unwrap_or(0) as usize;
    if !hole_ends.is_empty() {
        return match holes_done {
            0 => 0,
            n => hole_ends.get(n - 1).map_or(items_total, |&e| e + 1),
        };
    }
    let (done, total) = (
        job["items_done"].as_u64().unwrap_or(0) as usize,
        job["items_total"].as_u64().unwrap_or(0) as usize,
    );
    (done * items_total)
        .checked_div(total)
        .map_or(0, |step| step.min(items_total))
}

fn state_of(job: &serde_json::Value) -> RunState {
    match job["state"].as_str().unwrap_or("") {
        "running" => RunState::Running,
        "waiting_operator" => RunState::WaitPause(match job["pause"]["kind"].as_str() {
            Some("spindle_start") => Pause::SpindleStart,
            _ => Pause::ToolChange {
                tool: job["pause"]["tool"].as_u64().unwrap_or(0) as u8,
            },
        }),
        "done" => RunState::Done,
        "cancelled" => RunState::Cancelled,
        "failed" => RunState::Failed(
            job["message"]
                .as_str()
                .filter(|m| !m.is_empty())
                .unwrap_or("the job failed on the server")
                .to_string(),
        ),
        _ => RunState::Connecting,
    }
}

/// The head is asked every this many turns of the loop that follows a job (a turn is a quarter of a second).
const HEAD_EVERY: u32 = 8;

/// Reads the machine of the server and compares it with what the screen shows (see [`crate::server_link::check_setup`]).
fn check_server_setup(
    config: &ConnectionConfig,
    setup: &crate::server_link::Setup,
) -> Result<(), String> {
    use crate::server_link::{check_setup, error_text, Client};
    let client = Client::new(config);
    // an empty address or machine is told by the sending itself
    if client.address.is_empty() || client.machine.is_empty() {
        return Ok(());
    }
    let path = format!("/api/v1/machines/{}", path_segment(&client.machine));
    let (status, machine) = client.call("GET", &path, None)?;
    if status != 200 {
        return Err(error_text(status, &machine));
    }
    check_setup(setup, &machine)
}

fn follow_on_server(
    config: &ConnectionConfig,
    request: &serde_json::Value,
    hole_ends: &[usize],
    items_total: usize,
    shared: &Shared,
) -> Result<(), String> {
    use crate::server_link::{chain_refused, error_text, without_chain, Client};
    let client = Client::new(config);
    if client.address.is_empty() || client.machine.is_empty() {
        return Err("server_address and server_machine are not set in the connection file".into());
    }
    let jobs_path = format!("/api/v1/machines/{}/jobs", path_segment(&client.machine));
    let (mut status, mut job) = client.call("POST", &jobs_path, Some(request))?;
    let mut chain_dropped = false;
    if chain_refused(status, &job) {
        // an older server turns the chaining down: the job goes again without it and the run says so
        if let Some(plain) = without_chain(request) {
            (status, job) = client.call("POST", &jobs_path, Some(&plain))?;
            chain_dropped = true;
        }
    } else if status == 200 && crate::work_contract::rack_ignored(request, &job) {
        // a server that takes the field but does not say it used it
        chain_dropped = true;
    }
    if status != 200 {
        return Err(error_text(status, &job));
    }
    let id = job["id"]
        .as_str()
        .ok_or("the server did not give the job an id")?
        .to_string();
    if let Ok(mut n) = shared.notes.lock() {
        n.spindle_warnings = spindle_notes(&job["view"]);
        n.chain_dropped = chain_dropped;
        n.warnings = crate::work_contract::chain_answer(&job).warnings;
    }
    // a stop pressed, or the program closed, while the job was being made: the machine is never started
    let stop_asked = shared.cancel.load(Ordering::SeqCst);
    if stop_asked || shared.stop_following.load(Ordering::SeqCst) {
        let _ = client.call(
            "POST",
            &format!("/api/v1/jobs/{}/cancel", path_segment(&id)),
            None,
        );
        shared.set(RunState::Cancelled);
        return Ok(());
    }
    let cancel_path = format!("/api/v1/jobs/{}/cancel", path_segment(&id));
    let stop_path = format!("/api/v1/machines/{}/stop", path_segment(&client.machine));
    match client.call(
        "POST",
        &format!("/api/v1/jobs/{}/start", path_segment(&id)),
        None,
    ) {
        Ok((200, _)) => {}
        Ok((status, answer)) => {
            // a job the server kept but could not start is not left lying ready on it; while the cancel is not taken either, it is still followed
            if matches!(
                client.call("POST", &cancel_path, None),
                Ok((200..=299 | 404 | 409, _))
            ) {
                return Err(error_text(status, &answer));
            }
            shared.stop_wanted();
            shared.cancel.store(true, Ordering::SeqCst);
        }
        // no answer: the start may have reached the server, so the job is followed
        Err(why) => trouble(shared, Some(why)),
    }
    let mut cancelled = false;
    let mut machine_stopped = false;
    let mut lost = 0u32;
    // the node of the drill head, when the machine has one, is asked from time to time: a machine without one (404) or a node that does not answer is let go
    let (mut turn, mut head_failures) = (0u32, 0u32);
    loop {
        // the stop goes first; it is asked again at every turn until the server has taken it (or says the job is already over)
        let stop_pending = shared.cancel.load(Ordering::SeqCst) && !cancelled;
        // once the screen is left, a stop is asked for as long as the program runs: giving up would lose it in silence
        if shared.stop_following.load(Ordering::SeqCst) && !stop_pending {
            return Ok(());
        }
        if stop_pending {
            match client.call("POST", &cancel_path, None) {
                Ok((200..=299 | 404 | 409, _)) => {
                    cancelled = true;
                    shared.stop_settled();
                }
                // the cancel is not taken: the machine itself is told to stop, once
                _ if !machine_stopped => {
                    machine_stopped =
                        matches!(client.call("POST", &stop_path, None), Ok((200..=299, _)));
                }
                _ => {}
            }
        }
        if shared.stop_following.load(Ordering::SeqCst) {
            if cancelled {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(250));
            continue;
        }
        if head_failures < 2 && turn % HEAD_EVERY == 0 {
            match client.call(
                "GET",
                &format!(
                    "/api/v1/machines/{}/head/status",
                    path_segment(&client.machine)
                ),
                None,
            ) {
                Ok((200, head)) => {
                    head_failures = 0;
                    if let Ok(mut n) = shared.notes.lock() {
                        n.head_rpm = head["rpm"].as_f64();
                        n.head_temp_c = head["temp_c"].as_f64();
                    }
                }
                Ok((404, _)) => head_failures = 2,
                _ => head_failures += 1,
            }
        }
        turn = turn.wrapping_add(1);
        if shared.confirmed.swap(false, Ordering::SeqCst) {
            // the server refuses the answer when the job asks something else by then; the next reading shows what it asks
            let question = shared.answering.lock().ok().and_then(|mut q| q.take());
            let body = question.map(|q| serde_json::json!({ "question": q }));
            let _ = client.call(
                "POST",
                &format!("/api/v1/jobs/{}/confirm", path_segment(&id)),
                body.as_ref(),
            );
        }
        match client.call("GET", &format!("/api/v1/jobs/{}", path_segment(&id)), None) {
            Ok((200, job)) => {
                lost = 0;
                trouble(shared, None);
                shared
                    .next
                    .store(local_step(&job, hole_ends, items_total), Ordering::SeqCst);
                // kept before the state is shown, so that what is answered is never older than what is on the screen
                if let Ok(mut asked) = shared.asked.lock() {
                    *asked = job["pause"]["question"].as_str().map(str::to_string);
                }
                let state = state_of(&job);
                let finished = state.finished();
                if finished && state == RunState::Done {
                    shared.next.store(items_total, Ordering::SeqCst);
                }
                shared.set(state);
                if finished {
                    return Ok(());
                }
            }
            // the server no longer has the job
            Ok((404, body)) => return Err(error_text(404, &body)),
            // busy, too many requests, a token it no longer takes or no answer: the job may be running, so it stays followed and can be stopped
            Ok((status, body)) => {
                lost = lost.saturating_add(1);
                trouble(shared, Some(error_text(status, &body)));
            }
            Err(why) => {
                lost = lost.saturating_add(1);
                trouble(shared, Some(why));
            }
        }
        // a server that does not answer is asked less often
        thread::sleep(Duration::from_millis(if lost > 5 { 1000 } else { 250 }));
    }
}

fn trouble(shared: &Shared, why: Option<String>) {
    if let Ok(mut n) = shared.notes.lock() {
        n.link_trouble = why;
    }
}

// ---------------------------------------------------------------------------------------------------------------- by hand

/// Where a hand session (the Offset Teach window) is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeachState {
    /// Opening the link and homing the machine.
    Homing,
    /// Homed: the head follows the jogs.
    Ready,
    /// The head went home again and the drivers are off.
    Finished,
    Failed(String),
}

enum TeachCmd {
    /// A move relative to where the head is, in mm (X, Y, and Z downwards).
    Jog(f64, f64, f64),
    /// Z up, home again and drivers off.
    End,
    /// Stop at once.
    Cancel,
}

/// Stops a head moved by hand; the session has failed, not finished, when the orders of the stop did not all leave.
fn stop_by_hand<T: crate::protocol::Transport>(machine: &mut Machine<T>) -> Result<(), String> {
    machine.emergency_stop();
    match machine.stop_failure() {
        None => Ok(()),
        Some(why) => Err(MachineError::StopNotConfirmed(why.to_string()).to_string()),
    }
}

struct NoDialogs(Arc<AtomicBool>);

impl Hooks for NoDialogs {
    fn pause(&mut self, _pause: Pause) -> bool {
        true
    }
    fn progress(&mut self, _next: usize, _total: usize) {}
    fn cancelled(&mut self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// The travel of X and Y of the largest table, in mm: what [`TeachSession::start`] allows when the caller does not say its own.
pub const TEACH_DEFAULT_REACH_MM: (f64, f64) = (495.0, 325.0);

/// The deepest the head of a hand session may go, in mm below home: the depth of the machine, and never a number that is not finite.
fn teach_z_ceiling(jm: &JobMachine) -> f64 {
    if jm.max_depth_mm.is_finite() {
        jm.max_depth_mm.max(0.0)
    } else {
        0.0
    }
}

/// Where a jog of a hand session takes the head: X and Y stay on the table (0 to `reach_mm`), Z stays between home (0) and
/// `z_ceiling_mm` (Z downwards). A move that is not a finite number leaves the head where it is.
pub fn teach_target(
    pos: (f64, f64),
    z: f64,
    delta: (f64, f64, f64),
    reach_mm: (f64, f64),
    z_ceiling_mm: f64,
) -> ((f64, f64), f64) {
    let step = |from: f64, by: f64, top: f64| {
        if by.is_finite() {
            (from + by).clamp(0.0, top.max(0.0))
        } else {
            from
        }
    };
    (
        (
            step(pos.0, delta.0, reach_mm.0),
            step(pos.1, delta.1, reach_mm.1),
        ),
        step(z, delta.2, z_ceiling_mm),
    )
}

/// The machine moved by hand: it homes when the session starts, follows every [`TeachSession::jog`] and homes again at the end.
/// Used by the Offset Teach window of DRILLPRO and ROUTEPRO.
pub struct TeachSession {
    state: Arc<Mutex<TeachState>>,
    cancel: Arc<AtomicBool>,
    tx: std::sync::mpsc::Sender<TeachCmd>,
    /// The moves asked for that have not ended.
    pending: Arc<AtomicUsize>,
    /// [`TeachSession::end`] was asked for: the head is on its way home.
    ending: AtomicBool,
    handle: Option<JoinHandle<()>>,
}

impl TeachSession {
    /// A session within the travel of the largest table ([`TEACH_DEFAULT_REACH_MM`]); a program that knows its own table calls
    /// [`TeachSession::start_within`]. The head never goes deeper than the depth of the machine (`jm.max_depth_mm`) either.
    pub fn start(config: ConnectionConfig, jm: JobMachine) -> Self {
        Self::start_within(config, jm, TEACH_DEFAULT_REACH_MM)
    }

    /// `reach_mm` is the travel of X and Y from home: a jog never takes the head outside it, and never below the depth of
    /// the machine (`jm.max_depth_mm`, Z downwards from home).
    pub fn start_within(config: ConnectionConfig, jm: JobMachine, reach_mm: (f64, f64)) -> Self {
        Self::start_with_link(None, config, jm, reach_mm, (0.0, 0.0))
    }

    /// [`TeachSession::start_within`] that takes the head to `at_mm` (kept within the reach) after the reference run and is ready only once it is there,
    /// over `link` when one is given instead of the link of `config` (a simulator that is watched).
    pub fn start_with_link(
        link: Option<Box<dyn crate::protocol::Transport + Send>>,
        config: ConnectionConfig,
        jm: JobMachine,
        reach_mm: (f64, f64),
        at_mm: (f64, f64),
    ) -> Self {
        Self::start_after(None, link, config, jm, reach_mm, at_mm)
    }

    /// [`TeachSession::start_with_link`] that takes over from `previous`. A previous session that was ended is left to finish its way home, and one that
    /// was not is stopped; the link is opened only once it is over, because it holds the port until then. A stop of this session stops that one too.
    pub fn start_after(
        previous: Option<TeachSession>,
        link: Option<Box<dyn crate::protocol::Transport + Send>>,
        config: ConnectionConfig,
        jm: JobMachine,
        reach_mm: (f64, f64),
        at_mm: (f64, f64),
    ) -> Self {
        if let Some(p) = &previous {
            if !p.ending.load(Ordering::SeqCst) {
                p.cancel_now();
            }
        }
        // a session still at work when it is taken over has nobody else to tell how it ends
        let was_at_work = previous.as_ref().is_some_and(|p| !p.is_over());
        let state = Arc::new(Mutex::new(TeachState::Homing));
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel::<TeachCmd>();
        let (st, cn) = (state.clone(), cancel.clone());
        let z_ceiling = teach_z_ceiling(&jm);
        let pending = Arc::new(AtomicUsize::new(0));
        let moving = pending.clone();
        let handle = thread::spawn(move || {
            let set = |s: TeachState| {
                if let Ok(mut g) = st.lock() {
                    *g = s;
                }
            };
            let result = caught(|| -> Result<(), String> {
                if config.kind == crate::protocol::connection::Kind::Server {
                    return Err(
                        "the Offset window does not move a machine through the server".into(),
                    );
                }
                if let Some(previous) = previous {
                    while !previous.is_over() {
                        if cn.load(Ordering::SeqCst) {
                            // dropped on the way out, which stops it
                            return Ok(());
                        }
                        thread::sleep(Duration::from_millis(20));
                    }
                    // a head that failed on its way home (or a stop of it that did not leave) is not moved again without saying so
                    if let (true, TeachState::Failed(why)) = (was_at_work, previous.state()) {
                        return Err(why);
                    }
                }
                let link = match link {
                    Some(link) => link,
                    None => config
                        .open()
                        .map_err(|e| format!("{}: {e}", config.describe()))?,
                };
                let mut machine = Machine::new(link);
                machine.set_pacing(config.pacing());
                machine.set_tuning(config.tuning);
                machine.set_home_signal(config.home_signal);
                machine.connect().map_err(|e| format!("connecting: {e}"))?;
                machine
                    .arm(Verified::all())
                    .map_err(|e| format!("arming the machine: {e}"))?;
                // a panic of the work never leaves the head armed and moving with nothing asked of it
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
                    let start = JobBuilder::new(&jm).into_items();
                    let mut hooks = NoDialogs(cn.clone());
                    match run_items(&mut machine, &start, &mut hooks)
                        .map_err(|e| format!("reference run: {e}"))?
                    {
                        Outcome::Completed => {}
                        Outcome::Cancelled => return Ok(()),
                    }
                    let g = jm.geometry;
                    let (mut pos, mut z) = ((0.0f64, 0.0f64), 0.0f64);
                    let (start_at, _) =
                        teach_target(pos, z, (at_mm.0, at_mm.1, 0.0), reach_mm, z_ceiling);
                    if start_at != pos {
                        let steps = [Item::Steps(rapid_xy(pos, start_at, &g))];
                        match run_items(&mut machine, &steps, &mut hooks)
                            .map_err(|e| format!("moving the head: {e}"))?
                        {
                            Outcome::Completed => pos = start_at,
                            Outcome::Cancelled => return Ok(()),
                        }
                    }
                    set(TeachState::Ready);
                    loop {
                        let next = match rx.recv_timeout(Duration::from_millis(300)) {
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                                // an idle head is stopped too when the program is about to end (see `stop_for_exit`)
                                if cn.load(Ordering::SeqCst) {
                                    return stop_by_hand(&mut machine);
                                }
                                // a node stops a session it hears nothing from, and the person may take their time
                                let _ = machine.keep_alive();
                                continue;
                            }
                            other => other,
                        };
                        match next {
                            Ok(TeachCmd::Jog(..)) if cn.load(Ordering::SeqCst) => {
                                // the session was dropped: what is still queued never runs
                                return stop_by_hand(&mut machine);
                            }
                            Ok(TeachCmd::Jog(dx, dy, dz)) => {
                                let (to, new_z) =
                                    teach_target(pos, z, (dx, dy, dz), reach_mm, z_ceiling);
                                let mut steps = Vec::new();
                                if dx != 0.0 || dy != 0.0 {
                                    steps.extend(rapid_xy(pos, to, &g));
                                }
                                if dz != 0.0 {
                                    let d = new_z - z;
                                    if d != 0.0 {
                                        steps.extend(z_move(d.abs(), d > 0.0, g.z_max_feed(), &g));
                                    }
                                    z = new_z;
                                }
                                match run_items(&mut machine, &[Item::Steps(steps)], &mut hooks)
                                    .map_err(|e| format!("moving the head: {e}"))?
                                {
                                    Outcome::Completed => pos = to,
                                    Outcome::Cancelled => return Ok(()),
                                }
                                moving.fetch_sub(1, Ordering::SeqCst);
                            }
                            Ok(TeachCmd::End) | Err(_) => break,
                            Ok(TeachCmd::Cancel) => return stop_by_hand(&mut machine),
                        }
                    }
                    if z > 0.0 {
                        let lift = [Item::Steps(z_move(z, false, g.z_max_feed(), &g))];
                        match run_items(&mut machine, &lift, &mut hooks)
                            .map_err(|e| format!("lifting the head: {e}"))?
                        {
                            Outcome::Completed => {}
                            Outcome::Cancelled => return Ok(()),
                        }
                    }
                    let end = JobBuilder::new(&jm).finish();
                    run_items(&mut machine, &end, &mut hooks)
                        .map_err(|e| format!("returning to the origin: {e}"))?;
                    Ok(())
                }))
                .unwrap_or_else(|p| Err(stopped_after_panic(&mut machine, &*p)))
            });
            set(match result {
                Ok(()) => TeachState::Finished,
                Err(e) => TeachState::Failed(e),
            });
        });
        remember(Live::Hand {
            state: Arc::downgrade(&state),
            cancel: Arc::downgrade(&cancel),
        });
        TeachSession {
            state,
            cancel,
            tx,
            pending,
            ending: AtomicBool::new(false),
            handle: Some(handle),
        }
    }

    pub fn state(&self) -> TeachState {
        self.state
            .lock()
            .map(|g| g.clone())
            .unwrap_or(TeachState::Failed("internal error".into()))
    }

    /// Moves the head by this much (mm; Z positive is down). Moves queue up and run in order.
    pub fn jog(&self, dx_mm: f64, dy_mm: f64, dz_mm: f64) {
        self.pending.fetch_add(1, Ordering::SeqCst);
        let _ = self.tx.send(TeachCmd::Jog(dx_mm, dy_mm, dz_mm));
    }

    /// [`TeachSession::jog`] only when the head is there to take it: the session is ready and no move is in progress. Returns whether it was taken, so that
    /// a window never counts a move that will not be made and keys that repeat do not pile moves up.
    pub fn try_jog(&self, dx_mm: f64, dy_mm: f64, dz_mm: f64) -> bool {
        let free = self.state() == TeachState::Ready
            && !self.cancel.load(Ordering::SeqCst)
            && self.pending.load(Ordering::SeqCst) == 0;
        if free {
            self.jog(dx_mm, dy_mm, dz_mm);
        }
        free
    }

    /// Stops a head that is moving (the reference run, the way to the start or a jog): what is queued never runs, the drivers go off and the session is
    /// over. Returns `false`, and does nothing, when the head is at rest.
    pub fn stop(&self) -> bool {
        let moving = match self.state() {
            TeachState::Homing => true,
            TeachState::Ready => self.pending.load(Ordering::SeqCst) > 0,
            TeachState::Finished | TeachState::Failed(_) => false,
        };
        if moving {
            self.cancel.store(true, Ordering::SeqCst);
            let _ = self.tx.send(TeachCmd::Cancel);
        }
        moving
    }

    /// Z up, home again and drivers off; returns at once.
    pub fn end(&self) {
        self.ending.store(true, Ordering::SeqCst);
        let _ = self.tx.send(TeachCmd::End);
    }

    /// The session has let go of the machine.
    fn is_over(&self) -> bool {
        matches!(self.state(), TeachState::Finished | TeachState::Failed(_))
    }

    fn cancel_now(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        let _ = self.tx.send(TeachCmd::Cancel);
    }
}

impl Drop for TeachSession {
    fn drop(&mut self) {
        // a session dropped before it is over stops the machine, on its way home too: whoever wants it to get there hands it to `start_after`
        let over = self.is_over();
        if !over {
            self.cancel_now();
        }
        // waited for, as a job is: the program may be ending, and the stop leaves from that thread
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        if let (false, TeachState::Failed(why)) = (over, self.state()) {
            tell_on_the_way_out(&why);
        }
    }
}

#[cfg(test)]
mod takeover_tests {
    use super::*;

    #[test]
    fn a_session_opened_while_the_last_one_goes_home_lets_it_get_there() {
        let config = ConnectionConfig {
            home_signal: false,
            ..ConnectionConfig::default()
        };
        let machine = || {
            crate::job::job_machine(
                None,
                crate::protocol::motion::Geometry::default(),
                &ConnectionConfig::default(),
                1.6,
            )
        };
        let wait = |s: &TeachSession| {
            let t0 = std::time::Instant::now();
            while s.state() != TeachState::Ready {
                assert!(t0.elapsed() < Duration::from_secs(120), "{:?}", s.state());
                thread::sleep(Duration::from_millis(20));
            }
        };
        let first = TeachSession::start(config.clone(), machine());
        wait(&first);
        first.jog(5.0, 5.0, 0.5);
        first.end();
        let (state, cancelled) = (first.state.clone(), first.cancel.clone());
        let second = TeachSession::start_after(
            Some(first),
            None,
            config,
            machine(),
            (100.0, 100.0),
            (0.0, 0.0),
        );
        wait(&second);
        assert_eq!(*state.lock().unwrap(), TeachState::Finished);
        assert!(!cancelled.load(Ordering::SeqCst), "the way home was cut");
    }
}

#[cfg(test)]
mod server_notes_tests {
    use super::*;

    #[test]
    fn the_excesses_of_the_spindle_are_told_in_short_texts() {
        let view = serde_json::json!({"spindle_warnings": [
            {"code": "rpm_above_max", "tool": 1, "value": 60000, "limit": 24000},
            {"code": "rpm_below_min", "tool": 2, "value": 3000, "limit": 6000},
            {"code": "feed_xy_above_max", "tool": 1, "value": 2500, "limit": 1500},
        ]});
        assert_eq!(
            spindle_notes(&view),
            [
                "T1 60000>24000 rpm",
                "T2 3000<6000 rpm",
                "T1 2500>1500 mm/min"
            ]
        );
        assert!(spindle_notes(&serde_json::json!({})).is_empty());
        assert!(spindle_notes(&serde_json::json!({"spindle_warnings": []})).is_empty());
    }

    #[test]
    fn the_notes_become_lines_only_when_there_is_something_to_say() {
        let mut n = ServerNotes::default();
        assert_eq!((n.spindle_line(), n.head_line()), (None, None));
        n.spindle_warnings = vec!["T1 60000>24000 rpm".into(), "T2 3000<6000 rpm".into()];
        assert_eq!(
            n.spindle_line().as_deref(),
            Some("T1 60000>24000 rpm; T2 3000<6000 rpm")
        );
        n.head_rpm = Some(18000.4);
        assert_eq!(n.head_line().as_deref(), Some("18000 rpm"));
        n.head_temp_c = Some(35.25);
        assert_eq!(n.head_line().as_deref(), Some("18000 rpm  35.2 \u{b0}C"));
        n.head_rpm = None;
        assert_eq!(n.head_line().as_deref(), Some("35.2 \u{b0}C"));
    }
}

#[cfg(test)]
mod server_stop_tests {
    use super::*;
    use std::io::{Read, Write};

    /// A stand-in for the server that answers every request, holds the answer to the new job until `release` is set and keeps the request lines.
    fn stand_in(
        release: Arc<AtomicBool>,
        seen: Arc<Mutex<Vec<String>>>,
        body: &'static str,
        sent: Arc<Mutex<Vec<String>>>,
    ) -> String {
        stand_in_answering(release, seen, sent, move |_| ("200 OK", body))
    }

    /// [`stand_in`] that chooses the status and the body of each answer from its request line.
    fn stand_in_answering(
        release: Arc<AtomicBool>,
        seen: Arc<Mutex<Vec<String>>>,
        sent: Arc<Mutex<Vec<String>>>,
        answer: impl Fn(&str) -> (&'static str, &'static str) + Send + 'static,
    ) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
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
                let new_job = line.ends_with("/jobs");
                if line.ends_with("/confirm") {
                    let said = text.split_once("\r\n\r\n").map_or("", |(_, b)| b);
                    sent.lock().unwrap().push(said.to_string());
                }
                let (status, body) = answer(&line);
                seen.lock().unwrap().push(line);
                while new_job && !release.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(5));
                }
                let _ = write!(
                    s,
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        address
    }

    #[test]
    fn a_stop_pressed_while_the_job_is_being_made_never_starts_the_machine() {
        let release = Arc::new(AtomicBool::new(false));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let config = ConnectionConfig {
            kind: crate::protocol::connection::Kind::Server,
            server_address: stand_in(
                release.clone(),
                seen.clone(),
                r#"{"id":"j1","view":{}}"#,
                Arc::default(),
            ),
            server_machine: "m".into(),
            server_token: "t".into(),
            ..Default::default()
        };
        let run = RealRun::start_on_server(config, serde_json::json!({"kind": "drill"}), vec![], 1);
        let limit = std::time::Instant::now() + Duration::from_secs(20);
        while seen.lock().unwrap().is_empty() {
            assert!(
                std::time::Instant::now() < limit,
                "not asked: {:?}",
                run.state()
            );
            thread::sleep(Duration::from_millis(5));
        }
        run.cancel();
        release.store(true, Ordering::SeqCst);
        while !run.finished() {
            assert!(std::time::Instant::now() < limit, "{:?}", run.state());
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(run.state(), RunState::Cancelled);
        assert_eq!(
            seen.lock().unwrap().as_slice(),
            [
                "POST /api/v1/machines/m/jobs",
                "POST /api/v1/jobs/j1/cancel"
            ]
        );
    }

    #[test]
    fn a_stop_left_by_a_start_that_was_refused_is_counted_until_the_server_takes_it() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let takes_it = Arc::new(AtomicBool::new(false));
        let taking = takes_it.clone();
        let answer = move |line: &str| {
            if line.ends_with("/start") {
                ("409 Conflict", "{}")
            } else if line.ends_with("/cancel") && !taking.load(Ordering::SeqCst)
                || line.ends_with("/stop")
            {
                ("500 Internal Server Error", "{}")
            } else if line.ends_with("/head/status") {
                ("404 Not Found", "{}")
            } else {
                ("200 OK", r#"{"id":"j1","view":{},"state":"running"}"#)
            }
        };
        let config = ConnectionConfig {
            kind: crate::protocol::connection::Kind::Server,
            server_address: stand_in_answering(
                Arc::new(AtomicBool::new(true)),
                seen.clone(),
                Arc::default(),
                answer,
            ),
            server_machine: "m".into(),
            server_token: "t".into(),
            ..Default::default()
        };
        let run = RealRun::start_on_server(config, serde_json::json!({"kind": "drill"}), vec![], 1);
        let limit = std::time::Instant::now() + Duration::from_secs(30);
        let cancels = || {
            let seen = seen.lock().unwrap();
            seen.iter().filter(|l| l.ends_with("/cancel")).count()
        };
        // the second asking comes from the loop that follows the job: the first came with the refused start
        while cancels() < 2 {
            assert!(std::time::Instant::now() < limit, "{:?}", run.state());
            thread::sleep(Duration::from_millis(5));
        }
        assert!(run.stop_asked() && run.stop_undelivered());
        takes_it.store(true, Ordering::SeqCst);
        while run.stop_undelivered() {
            assert!(std::time::Instant::now() < limit, "never settled");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_confirmation_names_the_question_that_was_on_the_screen() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sent = Arc::new(Mutex::new(Vec::new()));
        let config = ConnectionConfig {
            kind: crate::protocol::connection::Kind::Server,
            server_address: stand_in(
                Arc::new(AtomicBool::new(true)),
                seen,
                r#"{"id":"j1","view":{},"state":"waiting_operator","pause":{"kind":"spindle_start","question":"q0a1b2c3"}}"#,
                sent.clone(),
            ),
            server_machine: "m".into(),
            server_token: "t".into(),
            ..Default::default()
        };
        let run = RealRun::start_on_server(config, serde_json::json!({"kind": "drill"}), vec![], 1);
        let limit = std::time::Instant::now() + Duration::from_secs(20);
        while run.state() != RunState::WaitPause(Pause::SpindleStart) {
            assert!(std::time::Instant::now() < limit, "{:?}", run.state());
            thread::sleep(Duration::from_millis(5));
        }
        run.confirm();
        while sent.lock().unwrap().is_empty() {
            assert!(std::time::Instant::now() < limit, "no confirmation sent");
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(sent.lock().unwrap()[0], r#"{"question":"q0a1b2c3"}"#);
    }

    #[test]
    fn a_recorded_run_writes_where_it_started_and_how_it_ended() {
        let folder = std::env::temp_dir().join(format!("eh3d-recorded-run-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let _ = std::fs::remove_file(folder.join(crate::runlog::FILE_NAME));
        let config = ConnectionConfig::default();
        let record = crate::runlog::Record::new(
            &folder,
            &config.tuning,
            crate::runlog::Facts {
                file: &folder.join("none.drl"),
                offset_mm: (0.0, 0.0),
                board_mm: 1.6,
                unit: "holes",
                marks: &[],
                left_out: 0,
                items: 0,
                estimate_s: 0.0,
            },
        );
        let run = RealRun::start_job(config, Vec::new(), Vec::new(), record);
        while !run.finished() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        drop(run);
        let text = std::fs::read_to_string(folder.join(crate::runlog::FILE_NAME)).unwrap();
        assert_eq!(text.lines().count(), 2, "{text}");
        assert!(text.contains(" connection=\"demo\" "), "{text}");
        assert!(text.contains(" end run="), "{text}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}

#[cfg(test)]
mod undelivered_stop_tests {
    use super::*;

    #[test]
    fn a_stop_for_a_server_that_does_not_answer_is_counted_until_the_run_is_over() {
        // a server that takes the connection and says nothing until the test lets go of it
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let (let_go, held) = std::sync::mpsc::channel::<()>();
        thread::spawn(move || {
            let connection = listener.accept();
            let _ = held.recv();
            drop((connection, listener));
        });
        let config = ConnectionConfig {
            kind: crate::protocol::connection::Kind::Server,
            server_address: address,
            server_machine: "m".into(),
            server_token: "t".into(),
            ..Default::default()
        };
        let run = RealRun::start_on_server(config, serde_json::json!({"kind": "drill"}), vec![], 1);
        run.cancel();
        assert!(run.stop_undelivered() && stops_undelivered() > 0);
        let_go.send(()).unwrap();
        let limit = std::time::Instant::now() + Duration::from_secs(60);
        while !run.finished() {
            assert!(std::time::Instant::now() < limit, "{:?}", run.state());
            thread::sleep(Duration::from_millis(5));
        }
        // the job was never made: nothing is left to stop
        while run.stop_undelivered() {
            assert!(std::time::Instant::now() < limit, "never settled");
            thread::sleep(Duration::from_millis(5));
        }
    }
}
