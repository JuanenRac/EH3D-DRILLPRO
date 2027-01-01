// =============================================================================
// EH3D-DRILLPRO - protocol/src/safety.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Safety gate between application code and the machine.
//!
//! The protocol was recovered from the original software and has not been confirmed on
//! hardware. [`Machine`] therefore refuses to send any motion byte until the caller states,
//! explicitly, that the bit map and the geometry have been verified.

use std::io;

use crate::latches::{
    run_ops, Latches, Op, Sequence, A_LEVEL_MASK, A_SPINDLE_RUN, B_SPINDLE_BRAKE,
};
use crate::{
    connect, run_paced_unless, run_paced_until_home, run_paced_with, ConnectError, ModemStatus,
    Pacing, Step, Transport,
};

/// What the operator has verified on the real machine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Verified {
    /// The meaning of the output bits (axis, direction, spindle) was confirmed.
    pub bit_map: bool,
    /// Steps per mm and speed limits were measured.
    pub geometry: bool,
}

impl Verified {
    pub fn all() -> Self {
        Self {
            bit_map: true,
            geometry: true,
        }
    }
    pub fn is_complete(self) -> bool {
        self.bit_map && self.geometry
    }
}

#[derive(Debug)]
pub enum MachineError {
    NotConnected,
    /// Motion was requested before [`Machine::arm`] was called with a complete [`Verified`].
    NotArmed,
    Connect(ConnectError),
    Io(io::Error),
    /// A stop was asked for and at least one of its orders did not leave this computer: the machine may still be moving or turning. The text says why.
    StopNotConfirmed(String),
    /// A reference search ended without the home line (RI: all three axes on their switches) rising.
    HomeNotFound,
    /// The fault line of the control unit (DCD: overload or error) was up between two holes or paths of a job.
    Fault,
}

impl From<io::Error> for MachineError {
    fn from(e: io::Error) -> Self {
        MachineError::Io(e)
    }
}

impl std::fmt::Display for MachineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MachineError::NotConnected => write!(f, "not connected to the control unit"),
            MachineError::NotArmed => {
                write!(f, "motion refused: bit map and geometry are not verified")
            }
            MachineError::Connect(e) => write!(f, "connection failed: {e}"),
            MachineError::Io(e) => write!(f, "I/O error: {e}"),
            MachineError::StopNotConfirmed(why) => {
                write!(
                    f,
                    "STOP NOT CONFIRMED: use the physical emergency stop ({why})"
                )
            }
            MachineError::HomeNotFound => {
                write!(f, "the reference search ended without the home signal")
            }
            MachineError::Fault => write!(f, "the machine reported a fault during the job"),
        }
    }
}

impl std::error::Error for MachineError {}

/// The machine inputs in the terms the original program uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Inputs {
    /// Home / limit switch (RI). The switches of all axes share this one line.
    pub limit: bool,
    /// Machine fault (DCD), for example spindle overload.
    pub fault: bool,
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunOutcome {
    /// Number of step bytes actually sent.
    pub sent: usize,
    pub limit_hit: bool,
    pub fault: bool,
}

/// The most planned motion, in microseconds, between two looks at the stop of a move that goes out byte by byte.
const STOP_SLICE_US: f64 = 100_000.0;

/// [`crate::run_steps`] that asks `stop` every [`STOP_SLICE_US`] of planned motion; the bytes and the pauses are the same. `since` is
/// the motion sent since it was last asked, carried from one call to the next. `Ok(false)` means stopped.
fn steps_unless<T: Transport>(
    t: &mut T,
    steps: &[Step],
    since: &mut f64,
    stop: &mut dyn FnMut() -> bool,
) -> io::Result<bool> {
    for s in steps {
        if *since >= STOP_SLICE_US {
            if stop() {
                return Ok(false);
            }
            *since = 0.0;
        }
        t.write_byte(s.byte)?;
        t.sleep_us(s.delay_us as u64);
        *since += s.delay_us;
    }
    Ok(true)
}

pub struct Machine<T: Transport> {
    transport: T,
    connected: bool,
    armed: bool,
    latches: Latches,
    pacing: Pacing,
    home_signal: bool,
    tuning: crate::tuning::Tuning,
    search_hint: Option<(u32, u32)>,
    /// The first output latch as the bytes sent leave it (it holds the run bit of the spindle).
    latch_a: u8,
    /// Why the last [`Machine::emergency_stop`] is not known to have left this computer.
    stop_failure: Option<String>,
}

impl<T: Transport> Machine<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            connected: false,
            armed: false,
            latches: Latches::default(),
            pacing: Pacing::default(),
            home_signal: false,
            tuning: crate::tuning::Tuning::default(),
            search_hint: None,
            latch_a: crate::latches::A_IDLE,
            stop_failure: None,
        }
    }

    /// How [`Machine::run`] times the steps (the default is one byte at a time, as the original does).
    pub fn set_pacing(&mut self, pacing: Pacing) {
        self.pacing = pacing;
    }

    /// The pacing to use for these steps. A move of Z alone always goes one byte at a time with the PC clock, whatever the
    /// connection: on the real machine the Z motor (which carries the spindle) lifts with full strength that way, and a paced
    /// stream with filler bytes between the steps leaves it weak and jerky (the filler seems to cut its holding current, which X and
    /// Y do not mind).
    fn pacing_for(&self, steps: &[Step]) -> Pacing {
        let z_only = !steps.is_empty()
            && steps
                .iter()
                .all(|s| s.byte & 0x10 != 0 && s.byte & 0x05 == 0);
        if z_only && self.tuning.z_pacing_bytes {
            Pacing::Bytes
        } else {
            self.pacing
        }
    }

    /// Says whether the control unit reports "all three axes on their switches" on the RI line (the real machine does,
    /// measured with DTR low). With it, [`crate::execute::run_items`] stops a reference search the moment RI rises and
    /// fails if it never does; without it the search is sent in full.
    pub fn set_home_signal(&mut self, on: bool) {
        self.home_signal = on;
    }

    /// The tuning values the machine's own rules use (the Z pacing, the sizes of the pieces of a move).
    pub fn set_tuning(&mut self, tuning: crate::tuning::Tuning) {
        self.tuning = tuning;
    }

    /// How far X and Y are from their switches (in steps), when that is known (after an unstick): the searches are then cut to it.
    pub fn set_search_hint(&mut self, hint: Option<(u32, u32)>) {
        self.search_hint = hint;
    }

    pub fn search_hint(&self) -> Option<(u32, u32)> {
        self.search_hint
    }

    pub fn tuning(&self) -> &crate::tuning::Tuning {
        &self.tuning
    }

    pub fn pacing(&self) -> Pacing {
        self.pacing
    }

    pub fn home_signal(&self) -> bool {
        self.home_signal
    }

    /// Runs the connection handshake (no motion). The link is opened for writing first (a node asks for it).
    pub fn connect(&mut self) -> Result<(), MachineError> {
        self.transport
            .arm_link()
            .map_err(|e| MachineError::Connect(ConnectError::Io(e.to_string())))?;
        connect(&mut self.transport).map_err(MachineError::Connect)?;
        self.connected = true;
        Ok(())
    }

    /// Allows motion. Fails unless every item of `verified` is set.
    pub fn arm(&mut self, verified: Verified) -> Result<(), MachineError> {
        if !self.connected {
            return Err(MachineError::NotConnected);
        }
        if !verified.is_complete() {
            return Err(MachineError::NotArmed);
        }
        self.armed = true;
        Ok(())
    }

    pub fn disarm(&mut self) {
        self.armed = false;
        let _ = self.transport.disarm_link();
    }

    /// Stops everything now: the queue held far from here is emptied, the stepper drivers are switched off and, when the spindle was started with the output
    /// latches, its run bit is released.
    /// Works whether or not the machine is armed; the machine is disarmed afterwards. Every order is tried even when an earlier one fails, and what
    /// failed is kept for [`Machine::stop_failure`]. The control unit answers nothing to a stop: all that can be known is whether the orders left.
    pub fn emergency_stop(&mut self) {
        self.armed = false;
        let mut failed = None;
        let aborted = self.transport.abort_link();
        // a node that took the abort has switched everything off itself, and refuses the bytes below because it is disarmed
        let cut_far_away = aborted.is_ok() && self.transport.abort_cuts_outputs();
        if let Err(e) = aborted {
            failed = Some(e.to_string());
        }
        match self.transport.set_spindle(0, false) {
            // only a node has a spindle of its own
            Err(e) if e.kind() != io::ErrorKind::Unsupported => failed = Some(e.to_string()),
            _ => {}
        }
        // 0xC0 is the latch value that switches the drivers off
        if let Err(e) = self.transport.write_byte(crate::bits::LATCH_B_IDLE) {
            if !cut_far_away {
                failed = Some(e.to_string());
            }
        }
        // the byte above does not reach the other latch, where the spindle was told to run; the auxiliary output stays as it is (it holds the chuck)
        if self.latch_a & A_SPINDLE_RUN != 0 {
            let off = self.latch_a & !(A_SPINDLE_RUN | A_LEVEL_MASK);
            match self.transport.write_byte(off) {
                Ok(()) => self.latch_a = off,
                Err(e) if !cut_far_away => failed = Some(e.to_string()),
                Err(_) => {}
            }
        }
        self.stop_failure = failed;
    }

    /// Why the last [`Machine::emergency_stop`] is not confirmed, or `None` when all its orders were sent.
    pub fn stop_failure(&self) -> Option<&str> {
        self.stop_failure.as_deref()
    }

    pub fn is_armed(&self) -> bool {
        self.armed
    }

    /// Reads the machine inputs (limit switches and sensors). Allowed without arming.
    pub fn inputs(&mut self) -> Result<ModemStatus, MachineError> {
        if !self.connected {
            return Err(MachineError::NotConnected);
        }
        Ok(self.transport.status()?)
    }

    /// Reads the limit and fault lines. Allowed without arming.
    pub fn read_inputs(&mut self) -> Result<Inputs, MachineError> {
        let s = self.inputs()?;
        Ok(Inputs {
            limit: s.ri,
            fault: s.dcd,
        })
    }

    /// Sends planned steps, reading the inputs after every `check_every` steps and stopping at the
    /// first limit or fault signal. Refused unless armed. Inputs are also read once before moving,
    /// so a machine that is already at a limit or in fault does not move.
    pub fn run_until_limit(
        &mut self,
        steps: &[Step],
        check_every: usize,
    ) -> Result<RunOutcome, MachineError> {
        if !self.armed {
            return Err(MachineError::NotArmed);
        }
        let start = self.read_inputs()?;
        if start.limit || start.fault {
            return Ok(RunOutcome {
                sent: 0,
                limit_hit: start.limit,
                fault: start.fault,
            });
        }
        let every = check_every.max(1);
        for (i, s) in steps.iter().enumerate() {
            self.transport.write_byte(s.byte)?;
            self.transport.sleep_us(s.delay_us as u64);
            if (i + 1) % every == 0 {
                let st = self.transport.status()?;
                if st.ri || st.dcd {
                    return Ok(RunOutcome {
                        sent: i + 1,
                        limit_hit: st.ri,
                        fault: st.dcd,
                    });
                }
            }
        }
        Ok(RunOutcome {
            sent: steps.len(),
            limit_hit: false,
            fault: false,
        })
    }

    /// Sends planned steps. Refused unless armed.
    pub fn run(&mut self, steps: &[Step]) -> Result<(), MachineError> {
        self.run_unless(steps, &mut || false).map(drop)
    }

    /// [`Machine::run`] that gives up when `stop` says so: on a move that goes out byte by byte it is asked every tenth of a second of
    /// motion, so a plunge does not run to its end. A move that goes out as one stream is sent whole, unless `stream_stop_ms` asks for
    /// it to be written in slices. `Ok(false)` means stopped: the caller stops the machine.
    pub fn run_unless(
        &mut self,
        steps: &[Step],
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<bool, MachineError> {
        self.send_unless(steps, 0.0, stop)
    }

    /// Sends planned steps paced by the serial line itself (see [`crate::paced_stream`]). Refused
    /// unless armed. Use this on a USB adapter, where single bytes written with pauses come out in bursts.
    pub fn run_paced(&mut self, steps: &[Step]) -> Result<(), MachineError> {
        if !self.armed {
            return Err(MachineError::NotArmed);
        }
        Ok(run_paced_with(
            &mut self.transport,
            steps,
            0.0,
            self.pacing == Pacing::StreamKeepDir,
        )?)
    }

    /// Like [`Machine::run`], but with a paced stream it returns while half of it is still going out (see
    /// [`crate::run_paced_ahead`]), so a caller that reads the inputs between pieces keeps the move continuous. The last piece of a
    /// move should be sent with [`Machine::run`], which waits for the end.
    pub fn run_ahead(&mut self, steps: &[Step]) -> Result<(), MachineError> {
        self.run_ahead_unless(steps, &mut || false).map(drop)
    }

    /// [`Machine::run_ahead`] that gives up as [`Machine::run_unless`] does.
    pub fn run_ahead_unless(
        &mut self,
        steps: &[Step],
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<bool, MachineError> {
        self.send_unless(steps, 0.5, stop)
    }

    fn send_unless(
        &mut self,
        steps: &[Step],
        ahead: f64,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<bool, MachineError> {
        if !self.armed {
            return Err(MachineError::NotArmed);
        }
        match self.pacing_for(steps) {
            Pacing::Bytes => Ok(steps_unless(&mut self.transport, steps, &mut 0.0, stop)?),
            pacing => self.stream_unless(steps, ahead, pacing == Pacing::StreamKeepDir, stop),
        }
    }

    /// A move as a continuous stream: whole (the stop waits for its end) or, with `stream_stop_ms`, in slices that hear the stop.
    fn stream_unless(
        &mut self,
        steps: &[Step],
        ahead: f64,
        keep: bool,
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<bool, MachineError> {
        let slice = self.tuning.stream_stop_ms;
        if slice == 0 {
            run_paced_with(&mut self.transport, steps, ahead, keep)?;
            return Ok(true);
        }
        Ok(run_paced_unless(
            &mut self.transport,
            steps,
            ahead,
            keep,
            slice,
            stop,
        )?)
    }

    /// Sends a search towards the switches and stops sending when the home line rises (RI: all three axes on their switches), which is
    /// seen within a chunk of the stream (`home_watch_chunk_bytes`) on a paced connection. Returns whether it rose. Refused unless
    /// armed. On a connection that sends one byte at a time the line is read between pieces of `home_check_piece_steps` steps instead.
    pub fn run_until_home(&mut self, steps: &[Step]) -> Result<bool, MachineError> {
        // the stop never says yes here, so there is always an answer
        Ok(self.run_until_home_unless(steps, &mut || false)? == Some(true))
    }

    /// [`Machine::run_until_home`] that gives up as [`Machine::run_unless`] does: `Ok(None)` means stopped.
    pub fn run_until_home_unless(
        &mut self,
        steps: &[Step],
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<Option<bool>, MachineError> {
        if !self.armed {
            return Err(MachineError::NotArmed);
        }
        let chunk = self.tuning.home_watch_chunk_bytes as usize;
        let pacing = self.pacing_for(steps);
        match pacing {
            Pacing::Bytes => {
                let piece = self.tuning.home_check_piece_steps.max(1) as usize;
                let mut since = 0.0;
                for part in steps.chunks(piece) {
                    if self.read_inputs()?.limit {
                        return Ok(Some(true));
                    }
                    if !steps_unless(&mut self.transport, part, &mut since, stop)? {
                        return Ok(None);
                    }
                }
                Ok(Some(self.read_inputs()?.limit))
            }
            // `home_watch_chunk_bytes = 0`: the search goes out as one unbroken stream and the line is read once, at the end. Every
            // reading in the middle is a gap of a few milliseconds in the stream, which makes the motor lose steps.
            Pacing::Stream | Pacing::StreamKeepDir if chunk == 0 => {
                if !self.stream_unless(steps, 0.0, pacing == Pacing::StreamKeepDir, stop)? {
                    return Ok(None);
                }
                Ok(Some(self.read_inputs()?.limit))
            }
            Pacing::Stream => Ok(Some(run_paced_until_home(
                &mut self.transport,
                steps,
                false,
                chunk,
            )?)),
            Pacing::StreamKeepDir => Ok(Some(run_paced_until_home(
                &mut self.transport,
                steps,
                true,
                chunk,
            )?)),
        }
    }

    /// Sends a timed sequence of latch writes (spindle, drivers ...). Refused unless armed.
    pub fn run_ops(&mut self, ops: &[Op]) -> Result<(), MachineError> {
        self.run_ops_unless(ops, &mut || false).map(drop)
    }

    /// [`Machine::run_ops`] whose waits give up when `stop` says so (asked every 50 ms), except while the spindle is braking: that wait
    /// and the release of the brake always run whole. `Ok(false)` means stopped: the caller stops the machine.
    pub fn run_ops_unless(
        &mut self,
        ops: &[Op],
        stop: &mut dyn FnMut() -> bool,
    ) -> Result<bool, MachineError> {
        if !self.armed {
            return Err(MachineError::NotArmed);
        }
        let mut braking = false;
        for op in ops {
            match *op {
                Op::Send(b) if b & 0xC0 == 0xC0 => braking = b & B_SPINDLE_BRAKE != 0,
                Op::WaitUs(us) if !braking => {
                    let mut left = us;
                    while left > 0 {
                        if stop() {
                            return Ok(false);
                        }
                        let piece = left.min(50_000);
                        self.transport.wait_us(piece);
                        left -= piece;
                    }
                    continue;
                }
                _ => {}
            }
            // a byte with bit 7 set and bit 6 clear writes the first latch
            let latch_a = match *op {
                Op::Send(b) if b & 0xC0 == 0x80 => Some(b),
                _ => None,
            };
            // a byte that starts the spindle counts even if sending it fails: it may have arrived
            if let Some(b) = latch_a.filter(|b| b & A_SPINDLE_RUN != 0) {
                self.latch_a = b;
            }
            run_ops(&mut self.transport, std::slice::from_ref(op))?;
            if let Some(b) = latch_a {
                self.latch_a = b;
            }
        }
        Ok(true)
    }

    /// Sets the spindle of the node (see [`Transport::set_spindle`]). Refused unless armed.
    pub fn set_spindle(&mut self, rpm: u32, reverse: bool) -> Result<(), MachineError> {
        if !self.armed {
            return Err(MachineError::NotArmed);
        }
        Ok(self.transport.set_spindle(rpm, reverse)?)
    }

    /// Sends a latch [`Sequence`] and, only if that succeeds, adopts its resulting latch state.
    pub fn apply(&mut self, seq: Sequence) -> Result<(), MachineError> {
        self.run_ops(&seq.ops)?;
        self.latches = seq.next;
        Ok(())
    }

    /// The latch state as last confirmed by a successful send.
    pub fn latches(&self) -> Latches {
        self.latches
    }

    pub fn into_transport(self) -> T {
        self.transport
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Tells the far end of the link that the program is still there (see [`Transport::keep_alive`]). Allowed without arming.
    pub fn keep_alive(&mut self) -> Result<(), MachineError> {
        Ok(self.transport.keep_alive()?)
    }

    /// Waits `us` microseconds on the link's own clock (a simulated link does not really wait).
    pub fn sleep_us(&mut self, us: u64) {
        self.transport.sleep_us(us);
    }
}
