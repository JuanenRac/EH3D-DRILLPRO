// =============================================================================
// EH3D-DRILLPRO - protocol/src/job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Complete drilling job, in the order the original program sends it.
//!
//! Reproduces, byte for byte, the traffic recorded from the original program (see
//! `tests/job_golden.rs`): drivers on, Z and XY homing, move to the first hole, tool change, spindle
//! start, the holes with their strokes at the travel height, spindle stop, and the return home.
//! Operator dialogs appear as [`Item::Pause`]; timing is only approximate.

use crate::latches::{spindle_level, Latches, Op};
use crate::motion::{z_levels, Geometry, ZParams};
use crate::{bits, plan_line, Step};

/// Machine data the job needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobMachine {
    pub geometry: Geometry,
    /// Offset added to every hole position, in mm.
    pub offset_mm: (f64, f64),
    pub max_depth_mm: f64,
    pub base_mm: f64,
    pub board_mm: f64,
    pub distance_tool_board_mm: f64,
    /// Longest diagonal XY search of the homing, in steps (26613 and 24019 on the two machines
    /// recorded; the original derives it from the configuration, the rule is not known).
    pub xy_search_steps: u32,
}

/// The rack of a machine with the automatic tool changer: the place of each tool as (X, Y, Z) in mm. Place 0 is the test pin, 1 to
/// 14 are the tools (15 holds the drill break detector).
#[derive(Debug, Clone, PartialEq)]
pub struct Rack {
    pub places: Vec<(f64, f64, f64)>,
    /// Which places the configuration gives a position to: a place with none is a gap, and the plan never goes to it.
    pub defined: Vec<bool>,
    /// How the chuck moves between the places. Without it the exchange is the one recorded on the original machines (a slide at depth from
    /// one place to the next); with it the used tool is left in its place, the chuck goes up over the tools and the next one is taken.
    pub travel: Option<RackTravel>,
    /// Places of the rack taken by the tools of the programs that went before this one in the same load (a routing job after a drilling job holds the
    /// cutters in the places that follow the drills): the tools of this job are in the places `first + 1`, `first + 2`...
    pub first: usize,
    /// The chuck holds, when the job starts, the last tool of the job before (in place `first`) instead of the test pin: the first exchange puts it back
    /// in its place and takes the first tool of this job from its own.
    pub carry_in: bool,
    /// The job ends with its last tool still in the chuck, for the job that follows in the same load to put it back in its place and take its own.
    pub carry_out: bool,
    /// Where each tool of the job is, when the person said so: the tool number and its place. A tool that is not in the list is taken from the place the
    /// order of the job gives it (`first + 1`, `first + 2`...), which is how a job without an assignment always worked.
    pub slots: Vec<(u8, usize)>,
    /// The place the last tool of the job before is in, when the chuck comes holding it (`carry_in`); without it, the place `first`.
    pub carry_slot: Option<usize>,
}

/// The lengths that decide how the chuck gets to a place of the rack and away from it (they come from the machine file).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RackTravel {
    /// Length of a tool, and from its ring to its tip, in mm: what stands up over the ring is the shank the chuck grips.
    pub tool_length_mm: f64,
    pub ring_to_tip_mm: f64,
    /// How far over the tops of the tools the empty chuck travels, in mm.
    pub clearance_mm: f64,
    /// The chuck comes into a place from this far along X (the free side of the bar) and goes out the same way; zero: straight down.
    pub approach_mm: f64,
}

impl Rack {
    /// A rack with every place defined, with the exchange recorded on the original machines.
    pub fn new(places: Vec<(f64, f64, f64)>) -> Rack {
        let defined = vec![true; places.len()];
        Rack {
            places,
            defined,
            travel: None,
            first: 0,
            carry_in: false,
            carry_out: false,
            slots: Vec::new(),
            carry_slot: None,
        }
    }

    /// The same rack with the place of each tool said by the person (see [`Rack::slots`]) and the place of the tool the chuck comes holding.
    pub fn with_slots(mut self, slots: Vec<(u8, usize)>, carry_slot: Option<usize>) -> Rack {
        self.slots = slots;
        self.carry_slot = carry_slot;
        self
    }

    /// The same rack for a job that follows others in the same load: `first` places are taken by the tools of the jobs before, and the chuck is
    /// handed on from one job to the next (`carry_in`) and to the next after it (`carry_out`).
    pub fn in_load(mut self, first: usize, carry_in: bool, carry_out: bool) -> Rack {
        self.first = first;
        self.carry_in = carry_in && first > 0;
        self.carry_out = carry_out;
        self
    }

    /// The place the chuck holds a tool from when the first exchange of the job begins (the test pin, or the last tool of the job before).
    pub fn start_place(&self) -> usize {
        if self.carry_in {
            self.carry_slot.unwrap_or(self.first)
        } else {
            0
        }
    }

    /// The place of the tool number `n` (counted from 0) of the job, and the place the chuck comes from for it: the tool before it, or the start place.
    pub fn exchange(&self, n: usize) -> (usize, usize) {
        let from = if n == 0 {
            self.start_place()
        } else {
            self.first + n
        };
        (from, self.first + n + 1)
    }

    /// The place of the tool `tool`, which is the number `n` (counted from 0) of the job: the one the person gave it, or the next one in the order of the job.
    pub fn place_of(&self, n: usize, tool: u8) -> usize {
        self.slots
            .iter()
            .find(|(t, _)| *t == tool)
            .map_or(self.first + n + 1, |(_, place)| *place)
    }

    /// The same exchange as [`Rack::exchange`] with the places the person gave: `tool` is the number `n` of the job and `before` the tool that was in the chuck
    /// from the tool before it (`None` for the first, which comes from the start place).
    pub fn exchange_of(&self, n: usize, tool: u8, before: Option<u8>) -> (usize, usize) {
        let from = match before {
            Some(prev) if n > 0 => self.place_of(n - 1, prev),
            _ if n == 0 => self.start_place(),
            _ => self.first + n,
        };
        (from, self.place_of(n, tool))
    }

    /// The place the last tool of a job of `tools` tools goes back to (`last` is its number): the place `first` when the job has no tool.
    pub fn return_place(&self, tools: usize, last: Option<u8>) -> usize {
        match (tools, last) {
            (0, _) => self.first,
            (n, Some(t)) => self.place_of(n - 1, t),
            (n, None) => self.first + n,
        }
    }

    /// The same rack with the chuck going over the tools between the places.
    pub fn with_travel(mut self, travel: RackTravel) -> Rack {
        self.travel = Some(travel);
        self
    }

    /// The first place among 0 to `last` (both included) that has no position, if there is one.
    pub fn first_gap(&self, last: usize) -> Option<usize> {
        (0..=last)
            .find(|&i| !self.defined.get(i).copied().unwrap_or(false) || i >= self.places.len())
    }

    /// The first place among 0 to `last` that is not inside what the machine reaches (X, Y and the depth of Z, all from zero), if there is one.
    pub fn first_outside(&self, last: usize, reach: (f64, f64, f64)) -> Option<usize> {
        // a rack with no places has none that is outside
        if self.places.is_empty() {
            return None;
        }
        (0..=last.min(self.places.len().saturating_sub(1))).find(|&i| {
            let (x, y, z) = self.places[i];
            !(0.0..=reach.0).contains(&x)
                || !(0.0..=reach.1).contains(&y)
                || !(0.0..=reach.2).contains(&z)
        })
    }

    /// How deep, in mm from home, the empty chuck travels between the places so that it clears the shanks of the tools in the bar (0 is
    /// home, the highest it goes): the shallowest place, less the shank over the ring and the clearance.
    pub fn lane_mm(&self) -> f64 {
        let Some(t) = self.travel else {
            return 0.0;
        };
        let top = self
            .places
            .iter()
            .zip(&self.defined)
            .filter(|(_, d)| **d)
            .map(|(p, _)| p.2)
            .fold(f64::MAX, f64::min);
        if top == f64::MAX {
            return 0.0;
        }
        (top - (t.tool_length_mm - t.ring_to_tip_mm).max(0.0) - t.clearance_mm).max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobTool {
    pub number: u8,
    pub extra_stroke_mm: f64,
    pub feed_mm_min: u32,
    pub spindle_rpm: u32,
}

/// A hole in file coordinates (mm, before the offset).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobHole {
    pub tool: u8,
    pub x_mm: f64,
    pub y_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// The operator must insert the tool and confirm.
    ToolChange { tool: u8 },
    /// The operator confirms the spindle start.
    SpindleStart,
}

/// The move of the "unstick" step: the two legs and how far each axis is from its switch afterwards.
#[derive(Debug, Clone, PartialEq)]
pub struct Unstick {
    pub x: Vec<Step>,
    pub y: Vec<Step>,
    /// Steps each axis must go back to reach its switch again (the distance moved plus the margin of the tuning).
    pub x_back: u32,
    pub y_back: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Steps(Vec<Step>),
    /// Steps towards the reference switches that stop as soon as the home line rises (when the machine reports it);
    /// otherwise they are sent in full and the control unit swallows the surplus at the switches.
    Search(Vec<Step>),
    /// A long search towards a switch that is skipped when the home line is already up (all three axes are on their switches, as
    /// when the machine is parked): the original goes straight to the calibration jump then. Without the home signal it is sent in full.
    Seek(Vec<Step>),
    /// Parked on the switches (the home line is up): X and Y leave them by a known distance, so the searches that follow can be short.
    /// Skipped when the line is down (positions unknown).
    Unstick(Unstick),
    Latch(Vec<Op>),
    /// The spindle of the node (a variable-frequency drive on the node's own outputs): speed in rpm (0 stops it) and how long to wait
    /// for it to reach that speed or to stop. Used instead of the control unit's spindle latches when the tuning says `spindle = node`.
    Spindle {
        rpm: u32,
        wait_ms: u32,
    },
    Pause(Pause),
}

/// One leg of the calibration jump: `count` steps of `byte`, smooth at both ends (the values are in [`crate::tuning::Tuning`]).
fn jump_leg(
    byte: u8,
    count: u32,
    reference: f64,
    max: f64,
    t: &crate::tuning::Tuning,
) -> Vec<Step> {
    let peak = t.jump_peak_hz.min(max);
    let start = (reference * t.jump_start_fraction).min(peak);
    ramped(
        byte,
        count,
        start,
        peak,
        (count / t.jump_ramp_parts.max(1)).max(1),
    )
}

/// Steps of constant rate, used by the homing searches.
fn run(byte: u8, count: u32, hz: f64) -> Vec<Step> {
    (0..count)
        .map(|_| Step {
            byte,
            delay_us: 1e6 / hz,
        })
        .collect()
}

/// `count` steps of one byte, accelerating from `start_hz` to `hz` over `ramp` steps at the start and slowing down the same way at the end.
fn ramped(byte: u8, count: u32, start_hz: f64, hz: f64, ramp: u32) -> Vec<Step> {
    (0..count)
        .map(|i| {
            let k = i.min(count - 1 - i).min(ramp) as f64;
            let r = if ramp == 0 { 1.0 } else { k / ramp as f64 };
            let f = start_hz.min(hz) + (hz - start_hz.min(hz)) * r;
            Step {
                byte,
                delay_us: 1e6 / f,
            }
        })
        .collect()
}

const XY_BACKOFF: u32 = 200;
const XY_REAPPROACH: u32 = 250;

struct Planner<'a> {
    m: &'a JobMachine,
    items: Vec<Item>,
    latches: Latches,
    /// Position in steps from the origin.
    pos: (i32, i32),
    /// Z depth in steps below home.
    z: u32,
    /// The tool changer of the ATC models: where the tools wait (see [`Rack`]).
    rack: Option<Rack>,
    /// The item that ends each unit of work (a hole, a path), in the order they are done.
    marks: Vec<usize>,
}

impl Planner<'_> {
    /// The unit of work that was just planned ends with the last item pushed.
    fn mark_done(&mut self) {
        self.marks.push(self.items.len().saturating_sub(1));
    }

    fn latch(&mut self, seq: crate::latches::Sequence) {
        self.latches = seq.next;
        self.items.push(Item::Latch(seq.ops));
    }

    /// Spindle on: the control unit's latches, or the node's spindle when the tuning says so.
    fn spindle_start(&mut self, rpm: u32) {
        let t = self.m.geometry.tuning;
        if t.spindle_node {
            self.items.push(Item::Spindle {
                rpm,
                wait_ms: t.spindle_start_wait(rpm),
            });
        } else {
            let s = self
                .latches
                .spindle_on(spindle_level(rpm), t.spindle_start_wait(rpm) as u64 * 1000);
            self.latch(s);
            if t.vacuum_aux {
                let v = self.latches.vacuum_on(spindle_level(rpm));
                self.latch(v);
            }
        }
    }

    /// Spindle off, and the drivers on again.
    fn spindle_stop(&mut self) {
        let t = self.m.geometry.tuning;
        if t.spindle_node {
            self.items.push(Item::Spindle {
                rpm: 0,
                wait_ms: t.spindle_stop_wait_ms,
            });
        } else {
            let off = self
                .latches
                .spindle_off(t.spindle_stop_wait_ms as u64 * 1000);
            self.latch(off);
        }
        // the control unit's own stop already ends with the drivers on; the original sends them again only on the manual models
        if self.rack.is_none() {
            let on = self.latches.drivers_on();
            self.latch(on);
        }
    }

    /// The chuck exchange of the tool changer: to the place `from` of the rack, Z down, chuck open (auxiliary output), a slide to the
    /// place `to`, chuck closed, Z up. As the original does it (recorded on the automatic models).
    fn chuck_swap(&mut self, from: usize, to: usize) {
        let Some(rack) = self.rack.clone() else {
            return;
        };
        let g = self.m.geometry;
        // a place with no position is never gone to (the job is refused before: see `Rack::first_gap`); here the exchange is simply not planned
        if rack.first_gap(from.max(to)).is_some() {
            return;
        }
        if let Some(travel) = rack.travel {
            self.chuck_swap_over(&rack, travel, from, to);
            return;
        }
        let place = |i: usize| {
            let (x, y, z) = rack.places[i];
            ((g.x_steps(x), g.y_steps(y)), g.z_steps(z))
        };
        let ((from_xy, z_from), (to_xy, _)) = (place(from), place(to));
        self.goto_xy(from_xy);
        self.z_down(z_from, g.z_max_hz);
        let open = self.latches.aux(true);
        self.latch(open);
        self.goto_xy(to_xy);
        let close = self.latches.aux(false);
        self.latch(close);
        self.z_up(z_from, g.z_max_hz);
    }

    /// Z to a depth in steps below home, whatever it is now.
    fn z_to_abs(&mut self, target: u32) {
        let hz = self.m.geometry.z_max_hz;
        if target >= self.z {
            self.z_down(target - self.z, hz);
        } else {
            self.z_up(self.z - target, hz);
        }
    }

    /// One visit to a place of the rack: in from the free side at the height the caller is at, down to the place, the last bit sideways
    /// into it, the chuck opened (`open`: the tool stays) or closed (the tool is taken), and out the same way. The chuck stays down.
    fn rack_visit(&mut self, rack: &Rack, travel: RackTravel, place: usize, open: bool) {
        let g = self.m.geometry;
        let (x, y, z) = rack.places[place];
        let approach = (g.x_steps(x + travel.approach_mm), g.y_steps(y));
        let spot = (g.x_steps(x), g.y_steps(y));
        self.goto_xy(approach);
        self.z_to_abs(g.z_steps(z));
        self.goto_xy(spot);
        let seq = self.latches.aux(open);
        self.latch(seq);
        self.goto_xy(approach);
    }

    /// The exchange with the chuck going over the tools: the tool in the chuck goes back to its own place (home height while it is held),
    /// up, over the bar to the place of the next one (at the height of the empty chuck), down, taken, and up to home again.
    fn chuck_swap_over(&mut self, rack: &Rack, travel: RackTravel, from: usize, to: usize) {
        let lane = self.m.geometry.z_steps(rack.lane_mm());
        self.z_to_abs(0);
        self.rack_visit(rack, travel, from, true);
        self.z_to_abs(lane);
        self.rack_visit(rack, travel, to, false);
        self.z_to_abs(0);
    }

    fn goto_xy(&mut self, target: (i32, i32)) {
        let g = &self.m.geometry;
        let steps = plan_line(
            target.0 - self.pos.0,
            target.1 - self.pos.1,
            g.start_hz,
            g.max_hz,
            g.ramp_steps,
        );
        if !steps.is_empty() {
            self.items.push(Item::Steps(steps));
        }
        self.pos = target;
    }

    fn z_down(&mut self, steps: u32, hz: f64) {
        if steps > 0 {
            self.items
                .push(Item::Steps(run(bits::ZDir::Down.step_byte(), steps, hz)));
            self.z += steps;
        }
    }

    fn z_up(&mut self, steps: u32, hz: f64) {
        let steps = steps.min(self.z);
        if steps > 0 {
            self.items
                .push(Item::Steps(run(bits::ZDir::Up.step_byte(), steps, hz)));
            self.z -= steps;
        }
    }

    /// Homing of Z: up to the switch at the Z maximum speed (with a ramp), then the second cycle at the reference speed:
    /// down a little and up again, to remove the switch's play. The control unit stops the axis at the switch itself.
    fn home_z(&mut self) {
        let g = &self.m.geometry;
        let t = &g.tuning;
        // The whole travel of Z, with a margin: the control unit swallows the surplus once the axis is on its switch.
        let search = t.z_search_steps.max(g.z_steps(self.m.max_depth_mm));
        let start = g.z_start_hz.min(t.z_start_hz);
        let top = g.z_max_hz.min(t.z_search_hz).max(start);
        self.items.push(Item::Seek(ramped(
            bits::ZDir::Up.step_byte(),
            search,
            start,
            top,
            t.z_ramp_steps,
        )));
        self.items.push(Item::Steps(run(
            bits::ZDir::Down.step_byte(),
            t.z_backoff_steps,
            g.z_ref_hz,
        )));
        self.items.push(Item::Steps(run(
            bits::ZDir::Up.step_byte(),
            t.z_approach_steps,
            g.z_ref_hz,
        )));
        self.z = 0;
    }

    /// The reference run of X and Y with its two cycles. The recorded original goes diagonally (`0x05` for the search); the
    /// real machine is homed axis by axis, as the original does on it: X to its switch, then Y, then the second cycle of each
    /// (back off, approach again, smoothly). Only the last search reads the home line (RI: all three axes home).
    fn xy_search(&mut self) {
        let g = self.m.geometry;
        let t = g.tuning;
        let (start, max, reference) = (g.start_hz, g.max_hz, g.ref_hz);
        if g.sequential_homing {
            let max_x = max.min(t.x_search_hz);
            let max = max.min(t.y_search_hz);
            let start = start.min(max);
            let (nx, ny) = (g.search_x_steps, g.search_y_steps);
            let ramp = t.search_ramp_steps;
            if t.unstick_mm > 0.0 {
                let (ux, uy) = (
                    g.x_steps(t.unstick_mm).unsigned_abs().max(1),
                    g.y_steps(t.unstick_mm).unsigned_abs().max(1),
                );
                self.items.push(Item::Unstick(Unstick {
                    x: jump_leg(bits::X_POS, ux, reference, max, &t),
                    y: jump_leg(bits::Y_POS, uy, reference, max, &t),
                    x_back: ux + t.search_hint_margin_steps,
                    y_back: uy + t.search_hint_margin_steps,
                }));
            }
            self.items
                .push(Item::Seek(ramped(bits::X_NEG, nx, start, max_x, ramp)));
            self.items
                .push(Item::Search(ramped(bits::Y_NEG, ny, start, max, ramp)));
            let (back, again) = (t.jump_backoff_steps, t.jump_approach_steps);
            self.items
                .push(Item::Steps(jump_leg(bits::X_POS, back, reference, max, &t)));
            self.items.push(Item::Steps(jump_leg(
                bits::X_NEG,
                again,
                reference,
                max,
                &t,
            )));
            self.items
                .push(Item::Steps(jump_leg(bits::Y_POS, back, reference, max, &t)));
            self.items.push(Item::Search(jump_leg(
                bits::Y_NEG,
                again,
                reference,
                max,
                &t,
            )));
            return;
        }
        let n = self.m.xy_search_steps as i32;
        self.items.push(Item::Search(plan_line(
            -n,
            -n,
            start,
            max,
            g.ramp_steps.max(150),
        )));
        let (b, r) = (XY_BACKOFF as i32, XY_REAPPROACH as i32);
        self.items
            .push(Item::Steps(plan_line(b, b, reference, reference, 0)));
        self.items
            .push(Item::Search(plan_line(-r, -r, reference, reference, 0)));
    }

    fn abs_steps(&self, hole: &JobHole) -> (i32, i32) {
        let g = &self.m.geometry;
        (
            g.x_steps(hole.x_mm + self.m.offset_mm.0),
            g.y_steps(hole.y_mm + self.m.offset_mm.1),
        )
    }
}

/// Builds a job whose moves are not holes (ROUTEPRO's paths): the start (drivers on and the reference runs), the spindle, the
/// operator's dialogs and the return are the same as in a drilling job.
pub struct JobBuilder<'a> {
    p: Planner<'a>,
}

impl<'a> JobBuilder<'a> {
    /// Drivers on (sent twice) and the reference runs of Z and of X and Y; the head is then at the origin, Z at the top.
    pub fn new(m: &'a JobMachine) -> Self {
        let mut p = Planner {
            m,
            items: Vec::new(),
            latches: Latches::default(),
            rack: None,
            marks: Vec::new(),
            pos: (0, 0),
            z: 0,
        };
        let on = p.latches.drivers_on();
        p.latch(on.clone());
        p.latch(on);
        p.home_z();
        p.xy_search();
        p.pos = (0, 0);
        Self { p }
    }

    /// The same job on a machine with the automatic tool changer: the tools of the job wait in the places of the rack, in the order they are used.
    pub fn with_rack(mut self, rack: Rack) -> Self {
        self.p.rack = Some(rack);
        self
    }

    /// Whether the job changes the tools by itself (it was given a rack).
    pub fn has_rack(&self) -> bool {
        self.p.rack.is_some()
    }

    /// The places of the exchange for the tool number `n` of the job (counted from 0), as the rack of the job says: the place the chuck comes from and the place
    /// of the tool. `None` without a rack.
    pub fn exchange(&self, n: usize) -> Option<(usize, usize)> {
        self.p.rack.as_ref().map(|r| r.exchange(n))
    }

    /// Whether the job is handed the chuck by the one before it in the same load, and whether it hands it on to the next (both false without a rack).
    pub fn carries(&self) -> (bool, bool) {
        self.p
            .rack
            .as_ref()
            .map_or((false, false), |r| (r.carry_in, r.carry_out))
    }

    /// The place of the last tool of a job of `tools` tools, which the exchange at the end puts back in its place.
    pub fn last_place(&self, tools: usize) -> usize {
        self.p.rack.as_ref().map_or(tools, |r| r.first + tools)
    }

    /// The same with the places the person gave to the tools: `tool` is the number `n` (counted from 0) of the job, `before` the tool that was in the chuck
    /// before it. `None` without a rack.
    pub fn exchange_of(&self, n: usize, tool: u8, before: Option<u8>) -> Option<(usize, usize)> {
        self.p.rack.as_ref().map(|r| r.exchange_of(n, tool, before))
    }

    /// The place the last tool of a job of `tools` tools (`last` is its number) is put back in, with the places the person gave.
    pub fn return_place(&self, tools: usize, last: Option<u8>) -> usize {
        self.p
            .rack
            .as_ref()
            .map_or(tools, |r| r.return_place(tools, last))
    }

    /// The exchange of the tool in the chuck for the next one: the chuck goes from the place `from` to the place `to` of the rack (place 0 is the
    /// test pin) and the drivers go on again. Nothing is planned without a rack.
    pub fn chuck_swap(&mut self, from: usize, to: usize) {
        if self.p.rack.is_none() {
            return;
        }
        self.p.chuck_swap(from, to);
        let on = self.p.latches.drivers_on();
        self.p.latch(on);
    }

    pub fn pause(&mut self, pause: Pause) {
        self.p.items.push(Item::Pause(pause));
    }

    /// The unit of work planned last (a path) is finished: the item pushed last ends it. The marks tell, from the item a run has reached, how many
    /// units are done, without guessing it from the shape of the steps.
    pub fn mark_done(&mut self) {
        self.p.mark_done();
    }

    /// What has been planned so far, without the end of the job: for a session that homes the machine and then goes on by hand.
    pub fn into_items(self) -> Vec<Item> {
        self.p.items
    }

    /// Spindle on at `rpm` (it waits for the spindle to reach speed).
    pub fn spindle_on(&mut self, rpm: u32) {
        self.p.spindle_start(rpm);
    }

    /// Spindle off (brake, release) and drivers on again.
    pub fn spindle_off(&mut self) {
        self.p.spindle_stop();
    }

    /// Moves Z down from the top to `steps` below it (or up to it) at the Z maximum speed.
    pub fn z_to(&mut self, steps: u32) {
        let hz = self.p.m.geometry.z_max_hz;
        if steps > self.p.z {
            let d = steps - self.p.z;
            self.p.z_down(d, hz);
        } else {
            self.p.z_up(self.p.z - steps, hz);
        }
    }

    /// Steps that leave the head at `end` (in steps from the origin) and Z where it was.
    pub fn steps(&mut self, steps: Vec<Step>, end: (i32, i32)) {
        if !steps.is_empty() {
            self.p.items.push(Item::Steps(steps));
        }
        self.p.pos = end;
    }

    /// Moves the head to `target` (steps from the origin) with the XY ramp.
    pub fn goto_xy(&mut self, target: (i32, i32)) {
        self.p.goto_xy(target);
    }

    /// The end of the job: Z up to the top, the fine Z reference again, back to the origin, the XY reference and drivers off.
    pub fn finish(self) -> Vec<Item> {
        self.finish_marked().0
    }

    /// Like [`JobBuilder::finish`], with the item that ends each unit marked by [`JobBuilder::mark_done`].
    pub fn finish_marked(mut self) -> (Vec<Item>, Vec<usize>) {
        let all = self.p.z;
        let hz = self.p.m.geometry.z_max_hz;
        self.p.z_up(all, hz);
        let z_ref = self.p.m.geometry.z_ref_hz;
        self.p.items.push(Item::Steps(run(
            bits::ZDir::Down.step_byte(),
            self.p.m.geometry.tuning.z_backoff_steps,
            z_ref,
        )));
        self.p.items.push(Item::Steps(run(
            bits::ZDir::Up.step_byte(),
            self.p.m.geometry.tuning.z_approach_steps,
            z_ref,
        )));
        self.p.goto_xy((0, 0));
        self.p.xy_search();
        let off = self.p.latches.drivers_off();
        self.p.latch(off);
        (self.p.items, self.p.marks)
    }
}

/// Plans a drilling job. `holes` must already be in drilling order, grouped by tool in the order
/// the tools are used; `tools` gives the data of each tool number.
pub fn plan_drill_job(m: &JobMachine, tools: &[JobTool], holes: &[JobHole]) -> Vec<Item> {
    plan_job(m, tools, holes, None, &[]).0
}

/// The same job on a table that is not flat: `lifts_mm[i]` is how much higher the table is under hole `i` than at the place the Z was set (negative where it is
/// lower), and the drill goes that much less (or more) deep there, so every hole has the same depth into the board. Holes without a lift are drilled as they are.
pub fn plan_drill_job_levelled(
    m: &JobMachine,
    tools: &[JobTool],
    holes: &[JobHole],
    lifts_mm: &[f64],
    rack: Option<&Rack>,
) -> Vec<Item> {
    plan_job(m, tools, holes, rack.cloned(), lifts_mm).0
}

/// The plan of a drilling job with the item that ends each hole, in the order the holes are drilled (the job groups them by tool). `lifts_mm` and `rack`
/// are as in [`plan_drill_job_levelled`]; empty and `None` for a flat table and the manual models.
pub fn plan_drill_job_marked(
    m: &JobMachine,
    tools: &[JobTool],
    holes: &[JobHole],
    lifts_mm: &[f64],
    rack: Option<&Rack>,
) -> (Vec<Item>, Vec<usize>) {
    plan_job(m, tools, holes, rack.cloned(), lifts_mm)
}

/// The same job on a machine with the automatic tool changer: the tools wait in the rack and the head changes them itself (the
/// chuck opens with the auxiliary output). Tool number N of the job is taken from place N of the rack, in the order the tools are
/// used (place 1 for the first tool used, 2 for the second, ...); place 0 is the test pin, where the cycle starts and ends.
pub fn plan_drill_job_atc(
    m: &JobMachine,
    tools: &[JobTool],
    holes: &[JobHole],
    rack: &Rack,
) -> Vec<Item> {
    plan_job(m, tools, holes, Some(rack.clone()), &[]).0
}

fn plan_job(
    m: &JobMachine,
    tools: &[JobTool],
    holes: &[JobHole],
    rack: Option<Rack>,
    lifts_mm: &[f64],
) -> (Vec<Item>, Vec<usize>) {
    let mut p = Planner {
        m,
        items: Vec::new(),
        latches: Latches::default(),
        pos: (0, 0),
        z: 0,
        rack,
        marks: Vec::new(),
    };
    let g = m.geometry;

    // Start: drivers on (sent twice), then homing.
    let on = p.latches.drivers_on();
    p.latch(on.clone());
    p.latch(on);
    p.home_z();
    p.xy_search();
    p.pos = (0, 0);

    // Tool groups in order of first use.
    let mut order: Vec<u8> = Vec::new();
    for h in holes {
        if !order.contains(&h.tool) {
            order.push(h.tool);
        }
    }

    for (gi, &tool_no) in order.iter().enumerate() {
        let tool = tools
            .iter()
            .copied()
            .find(|t| t.number == tool_no)
            .unwrap_or(JobTool {
                number: tool_no,
                extra_stroke_mm: 0.0,
                feed_mm_min: 1000,
                spindle_rpm: 60_000,
            });
        let group: Vec<(&JobHole, f64)> = holes
            .iter()
            .enumerate()
            .filter(|(_, h)| h.tool == tool_no)
            .map(|(i, h)| (h, lifts_mm.get(i).copied().unwrap_or(0.0)))
            .collect();
        let first = p.abs_steps(group[0].0);
        let levels = z_levels(
            &ZParams {
                max_depth_mm: m.max_depth_mm,
                base_mm: m.base_mm,
                board_mm: m.board_mm,
                distance_tool_board_mm: m.distance_tool_board_mm,
                extra_stroke_mm: tool.extra_stroke_mm,
            },
            &g,
        );
        let feed_hz = g.z_hz(tool.feed_mm_min as f64);
        let fast_hz = g.z_max_hz;

        if p.rack.is_some() {
            // The tool changer: from the place of the tool that was in the chuck (place 0, the test pin, at the start) to the place of
            // this one, then to the first hole; the drivers go on again before the spindle starts.
            let before = gi.checked_sub(1).map(|k| order[k]);
            let (from, to) = p
                .rack
                .as_ref()
                .map_or((gi, gi + 1), |r| r.exchange_of(gi, tool_no, before));
            p.chuck_swap(from, to);
            p.goto_xy(first);
            let on = p.latches.drivers_on();
            p.latch(on);
            // a job that goes on from another one in the same load does not ask for the spindle again
            let carried = p.rack.as_ref().is_some_and(|r| r.carry_in);
            if gi == 0 && !carried {
                p.items.push(Item::Pause(Pause::SpindleStart));
            }
            p.spindle_start(tool.spindle_rpm);
        } else if gi == 0 {
            // The first tool: go to the first hole, then confirm the tool, drivers on again.
            p.goto_xy(first);
            p.items
                .push(Item::Pause(Pause::ToolChange { tool: tool_no }));
            let on = p.latches.drivers_on();
            p.latch(on);
            p.items.push(Item::Pause(Pause::SpindleStart));
            p.spindle_start(tool.spindle_rpm);
        } else {
            // Later tools: the operator changes the tool where the head stopped, the spindle starts,
            // then the head goes to the first hole.
            p.items
                .push(Item::Pause(Pause::ToolChange { tool: tool_no }));
            p.spindle_start(tool.spindle_rpm);
            p.goto_xy(first);
        }

        for (hi, (h, lift)) in group.iter().enumerate() {
            if hi > 0 {
                let t = p.abs_steps(h);
                p.goto_xy(t);
            }
            // where the table is higher the hole is not as deep in steps from home, where it is lower it is deeper
            let shift = g.z_steps(lift.abs()) as i64 * if *lift >= 0.0 { -1 } else { 1 };
            let end = (levels.end_steps as i64 + shift).max(0) as u32;
            if end >= p.z {
                p.z_down(end - p.z, feed_hz);
            } else {
                p.z_up(p.z - end, fast_hz);
            }
            if let Some((_, next)) = group.get(hi + 1) {
                // on a table that is not flat the next hole may be higher: go up as much more, so that the travel keeps its free stroke over it
                let next_shift = g.z_steps(next.abs()) as i64 * if *next >= 0.0 { -1 } else { 1 };
                let more = (shift - next_shift).max(0) as u32;
                let up = levels.stroke_steps.saturating_add(more).min(p.z);
                p.z_up(up, fast_hz);
            } else {
                let all = p.z;
                p.z_up(all, fast_hz);
            }
            p.mark_done();
        }

        // Spindle stop (brake, release run, release brake) and drivers on again.
        p.spindle_stop();
    }

    // The last tool goes back to its place and the chuck is left closed on the test pin's place.
    // (a job that is followed by another one in the same load leaves it in the chuck: the next one exchanges it)
    if let Some((back, keep)) = p.rack.as_ref().map(|r| {
        (
            r.return_place(order.len(), order.last().copied()),
            r.carry_out,
        )
    }) {
        if !keep {
            p.chuck_swap(back, 0);
            let on = p.latches.drivers_on();
            p.latch(on);
        }
    }

    // Return: Z fine search again, back to the origin, XY search, drivers off.
    let z_ref = p.m.geometry.z_ref_hz;
    p.items.push(Item::Steps(run(
        bits::ZDir::Down.step_byte(),
        p.m.geometry.tuning.z_backoff_steps,
        z_ref,
    )));
    p.items.push(Item::Steps(run(
        bits::ZDir::Up.step_byte(),
        p.m.geometry.tuning.z_approach_steps,
        z_ref,
    )));
    p.goto_xy((0, 0));
    p.xy_search();
    let off = p.latches.drivers_off();
    p.latch(off);
    (p.items, p.marks)
}

/// Every byte the plan sends, in order (pauses and waits omitted).
pub fn flatten_bytes(items: &[Item]) -> Vec<u8> {
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::Steps(s) | Item::Search(s) | Item::Seek(s) => {
                out.extend(s.iter().map(|x| x.byte))
            }
            Item::Latch(ops) => {
                out.extend(
                    ops.iter()
                        .filter_map(|o| if let Op::Send(b) = o { Some(*b) } else { None }),
                )
            }
            // pauses are not bytes, and the unstick only happens when the machine is parked (it depends on the home line)
            Item::Pause(_) | Item::Unstick(_) | Item::Spindle { .. } => {}
        }
    }
    out
}

/// Run-length view of a byte sequence, for comparing against recorded traffic.
pub fn run_lengths(bytes: &[u8]) -> Vec<(u8, usize)> {
    let mut v: Vec<(u8, usize)> = Vec::new();
    for &b in bytes {
        match v.last_mut() {
            Some((x, n)) if *x == b => *n += 1,
            _ => v.push((b, 1)),
        }
    }
    v
}
