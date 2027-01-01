// =============================================================================
// EH3D-DRILLPRO - src/job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Drilling job: ordering of holes and the move/drill sequence sent to the machine.

use crate::config::MachineSettings;
use crate::ncd::{DrillFile, Hole, MIL_MM};
use crate::protocol::connection::ConnectionConfig;
use crate::protocol::job::{JobMachine, Rack, RackTravel};
use crate::protocol::Step;
use crate::tools::Tool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sorting {
    None,
    XFirst,
    YFirst,
    /// Columns by X with the Y direction alternating (meander), within each tool.
    Special,
}

impl Sorting {
    /// The sorting a name stands for (`none`, `x`, `y` or `special`, in any case; `x-first`, `y-first` and `meander` are the same), or `None` for any other word.
    pub fn parse(name: &str) -> Option<Sorting> {
        match name.trim().to_ascii_lowercase().as_str() {
            "none" | "file" => Some(Sorting::None),
            "x" | "x-first" | "xfirst" => Some(Sorting::XFirst),
            "y" | "y-first" | "yfirst" => Some(Sorting::YFirst),
            "special" | "meander" => Some(Sorting::Special),
            _ => None,
        }
    }

    /// The name `parse` reads back.
    pub fn name(self) -> &'static str {
        match self {
            Sorting::None => "none",
            Sorting::XFirst => "x",
            Sorting::YFirst => "y",
            Sorting::Special => "special",
        }
    }
}

pub use crate::protocol::motion::Geometry;

/// Orders holes by tool (in order of first use), then by the chosen strategy within each tool.
pub fn sort_holes(file: &DrillFile, how: Sorting) -> Vec<Hole> {
    let mut out = Vec::with_capacity(file.holes.len());
    for &t in &file.tools {
        let mut group: Vec<Hole> = file.holes.iter().filter(|h| h.tool == t).cloned().collect();
        match how {
            Sorting::None => {}
            Sorting::XFirst => group.sort_by_key(|h| (h.x_mil, h.y_mil)),
            Sorting::YFirst => group.sort_by_key(|h| (h.y_mil, h.x_mil)),
            Sorting::Special => group = meander(group),
        }
        out.extend(group);
    }
    out
}

/// The original program's "special" sorting: columns by X, and inside each column the holes are
/// visited alternately upwards and downwards in Y (a meander), starting upwards.
/// Verified on a grid of scrambled holes; whether holes whose X differs by a few mils count as one
/// column is not known (here only an equal X does).
fn meander(mut group: Vec<Hole>) -> Vec<Hole> {
    group.sort_by_key(|h| (h.x_mil, h.y_mil));
    let mut out = Vec::with_capacity(group.len());
    let mut i = 0;
    let mut upwards = true;
    while i < group.len() {
        let x = group[i].x_mil;
        let mut j = i;
        while j < group.len() && group[j].x_mil == x {
            j += 1;
        }
        let column = &group[i..j];
        if upwards {
            out.extend_from_slice(column);
        } else {
            out.extend(column.iter().rev().cloned());
        }
        upwards = !upwards;
        i = j;
    }
    out
}

/// How many holes repeat the place of an earlier hole of the same tool (the same tool at the same place, to the mil): a hole drilled twice costs time and wears the drill.
pub fn duplicate_holes(holes: &[Hole]) -> usize {
    let mut seen = std::collections::HashSet::new();
    holes
        .iter()
        .filter(|h| !seen.insert((h.tool, h.x_mil, h.y_mil)))
        .count()
}

/// The holes without the repeats (the first hole at each place of each tool stays, in the order of the file) and how many were left out.
pub fn without_duplicates(holes: &[Hole]) -> (Vec<Hole>, usize) {
    let mut seen = std::collections::HashSet::new();
    let kept: Vec<Hole> = holes
        .iter()
        .filter(|h| seen.insert((h.tool, h.x_mil, h.y_mil)))
        .cloned()
        .collect();
    let dropped = holes.len() - kept.len();
    (kept, dropped)
}

/// What one tool does in a job: how many holes it drills and how far the drill travels between them (from the first hole of the tool to the last, in the order given).
#[derive(Debug, Clone, PartialEq)]
pub struct ToolLine {
    pub tool: u8,
    pub holes: usize,
    pub travel_mm: f64,
}

/// One line for each tool of a job, in the order the tools first appear.
pub fn tool_lines(holes: &[crate::protocol::job::JobHole]) -> Vec<ToolLine> {
    let mut lines: Vec<ToolLine> = Vec::new();
    let mut last: Vec<(f64, f64)> = Vec::new();
    for h in holes {
        match lines.iter().position(|l| l.tool == h.tool) {
            Some(i) => {
                lines[i].holes += 1;
                lines[i].travel_mm += (h.x_mm - last[i].0).hypot(h.y_mm - last[i].1);
                last[i] = (h.x_mm, h.y_mm);
            }
            None => {
                lines.push(ToolLine {
                    tool: h.tool,
                    holes: 1,
                    travel_mm: 0.0,
                });
                last.push((h.x_mm, h.y_mm));
            }
        }
    }
    lines
}

/// Total rapid travel in mm for a visiting order starting at the origin.
pub fn travel_mm(holes: &[Hole]) -> f64 {
    let (mut px, mut py, mut total) = (0.0f64, 0.0f64, 0.0f64);
    for h in holes {
        let (x, y) = (h.x_mil as f64 * MIL_MM, h.y_mil as f64 * MIL_MM);
        total += ((x - px).powi(2) + (y - py).powi(2)).sqrt();
        px = x;
        py = y;
    }
    total
}

/// Bounding box in mm: (min_x, min_y, max_x, max_y).
pub fn bounds_mm(holes: &[Hole]) -> Option<(f64, f64, f64, f64)> {
    let first = holes.first()?;
    let mut b = (first.x_mm(), first.y_mm(), first.x_mm(), first.y_mm());
    for h in holes {
        b.0 = b.0.min(h.x_mm());
        b.1 = b.1.min(h.y_mm());
        b.2 = b.2.max(h.x_mm());
        b.3 = b.3.max(h.y_mm());
    }
    Some(b)
}

/// Steps for the XY move from `from` to `to` (both in mil).
pub fn move_steps(from: (i32, i32), to: (i32, i32), g: &Geometry) -> Vec<Step> {
    let mm = |p: (i32, i32)| (p.0 as f64 * MIL_MM, p.1 as f64 * MIL_MM);
    crate::protocol::motion::rapid_xy(mm(from), mm(to), g)
}

/// Z stroke steps for a tool: down then up (`board_mm` + the tool extra stroke, in mm).
pub fn drill_steps(tool: &Tool, board_mm: f64, g: &Geometry) -> Vec<Step> {
    crate::protocol::motion::drill_stroke(
        board_mm + tool.extra_stroke_mm,
        tool.feed_mm_min as f64,
        g,
    )
}

/// The geometry of a machine from its configuration file (the correction coefficients and the speeds); neutral values without one.
pub fn geometry_from(settings: Option<&MachineSettings>) -> Geometry {
    settings
        .map(|m| {
            Geometry::with_correction(m.correction.0, m.correction.1, m.correction.2).with_speeds(
                (
                    m.speed_xy.0 as f64,
                    m.speed_xy.1 as f64,
                    m.speed_xy.2 as f64,
                ),
                (m.speed_z.0 as f64, m.speed_z.1 as f64, m.speed_z.2 as f64),
            )
        })
        .unwrap_or_default()
}

/// The machine data a job needs, from the configuration file of the machine and the connection chosen for it. On a real machine the
/// speeds are capped at what the motors keep up with, the values found by trying the machine (`connection.tuning`) are used and the
/// reference run goes axis by axis, each search a little longer than that axis's travel. `default_board_mm` is the thickness of the
/// board when there is no configuration file. Shared by DRILLPRO, ROUTEPRO and the EH3D server.
pub fn job_machine(
    settings: Option<&MachineSettings>,
    geometry: Geometry,
    connection: &ConnectionConfig,
    default_board_mm: f64,
) -> JobMachine {
    let mut geometry = geometry;
    if connection.is_real() {
        geometry = geometry.capped(connection.xy_hz_limit, connection.z_hz_limit);
        geometry.tuning = connection.tuning;
        geometry.ramp_steps = connection.tuning.travel_ramp_steps;
        geometry.sequential_homing = true;
        if let Some(m) = settings {
            let margin = 1.0 + connection.tuning.search_margin_percent / 100.0;
            geometry.search_x_steps = geometry.x_steps(m.clip_mm.0 * margin).unsigned_abs();
            geometry.search_y_steps = geometry.y_steps(m.clip_mm.1 * margin).unsigned_abs();
        }
    }
    if let Some(m) = settings {
        apply_machine_file(&mut geometry, m);
    }
    match settings {
        Some(m) => JobMachine {
            geometry,
            offset_mm: m.offset_mm,
            max_depth_mm: m.z_max_depth_mm,
            base_mm: m.base_mm,
            board_mm: m.board_mm,
            distance_tool_board_mm: m.distance_tool_board_mm,
            xy_search_steps: 26_613,
        },
        None => JobMachine {
            geometry,
            offset_mm: (0.0, 0.0),
            max_depth_mm: 37.3,
            base_mm: 12.0,
            board_mm: default_board_mm,
            distance_tool_board_mm: 16.0,
            xy_search_steps: 26_613,
        },
    }
}

/// Why a job with the tool changer is refused before it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RackRefusal {
    /// More tools than the rack holds (the number it holds).
    TooManyTools(usize),
    /// A place the job goes to has no position in the machine file (its number).
    Gap(usize),
    /// A place is where the machine does not reach (its number).
    Outside(usize),
}

impl RackRefusal {
    /// The sentence that tells the person, in their language.
    pub fn message(&self, lang: crate::i18n::Lang) -> String {
        use crate::texts::{tr, Text};
        match self {
            RackRefusal::TooManyTools(n) => format!("{} {n})", tr(lang, Text::TooManyTools)),
            RackRefusal::Gap(i) => format!("{}: {i}", tr(lang, Text::RackGap)),
            RackRefusal::Outside(i) => format!("{}: {i}", tr(lang, Text::RackOutside)),
        }
    }
}

/// The rack of the machine file as it is: every place with a position, the ones the file does not give marked as gaps, and how the chuck travels. `None` for a
/// machine that is changed by hand (it has no places, or its file does not ask for the automatic change).
fn rack_of(m: &MachineSettings) -> Option<Rack> {
    if !m.auto_change || m.atc.is_empty() {
        return None;
    }
    let size = m.atc.iter().map(|a| a.index as usize).max().unwrap_or(0) + 1;
    let mut places = vec![(0.0, 0.0, 0.0); size];
    let mut defined = vec![false; size];
    for a in &m.atc {
        places[a.index as usize] = (a.x_mm, a.y_mm, a.z_mm);
        defined[a.index as usize] = true;
    }
    let r = m.rack;
    let mut rack = Rack::new(places).with_travel(RackTravel {
        tool_length_mm: r.tool_length_mm,
        ring_to_tip_mm: r.ring_to_tip_mm,
        clearance_mm: r.clearance_mm,
        approach_mm: r.approach_mm,
    });
    rack.defined = defined;
    Some(rack)
}

/// What the machine reaches along X, Y and Z (the bar stands past the edge of the table along X by as much as the file allows).
fn rack_reach(m: &MachineSettings) -> (f64, f64, f64) {
    (
        m.clip_mm.0 + m.rack.reach_x_mm,
        m.clip_mm.1,
        m.z_max_depth_mm,
    )
}

/// The rack of the tool changer from the machine file, when the machine has one and its file asks for the automatic change (place 0 is the test pin,
/// 1 to 14 the tools and 15 the drill break detector); `None` for a machine that is changed by hand. A job with `tools` tools is refused when the
/// rack has no place for them, when a place it goes to has no position, or when one is where the machine does not reach (the bar stands past the
/// edge of the table along X, by as much as the file allows). Shared by DRILLPRO, ROUTEPRO and the modern interface.
pub fn job_rack(
    settings: Option<&MachineSettings>,
    tools: usize,
) -> Result<Option<Rack>, RackRefusal> {
    let Some(m) = settings else {
        return Ok(None);
    };
    let Some(rack) = rack_of(m) else {
        return Ok(None);
    };
    // the rack has a place per tool (1 to 14): a job with more tools cannot be changed by the machine
    if tools + 2 > rack.places.len() {
        return Err(RackRefusal::TooManyTools(
            rack.places.len().saturating_sub(2),
        ));
    }
    // the places the job goes to (the test pin, one for each tool, and the one the last tool is put back in) must all have a position: a gap would
    // send the chuck to the origin of the table
    if let Some(gap) = rack.first_gap(tools) {
        return Err(RackRefusal::Gap(gap));
    }
    // and each of them must be where the machine can go
    if let Some(out) = rack.first_outside(tools, rack_reach(m)) {
        return Err(RackRefusal::Outside(out));
    }
    let visited = 0..rack.places.len().min(tools + 1);
    check_approach(&rack, rack_reach(m), visited)?;
    Ok(Some(rack))
}

/// The chuck comes to a place and leaves it from `approach_mm` beside it along X: that point too has to be one the machine reaches, or the axis runs
/// into its switch and the position is lost.
fn check_approach(
    rack: &Rack,
    reach: (f64, f64, f64),
    places: impl IntoIterator<Item = usize>,
) -> Result<(), RackRefusal> {
    let approach = rack.travel.as_ref().map_or(0.0, |t| t.approach_mm);
    for place in places {
        let x = rack.places[place].0 + approach;
        if !(0.0..=reach.0).contains(&x) {
            return Err(RackRefusal::Outside(place));
        }
    }
    Ok(())
}

/// The same rack for a job that is one of several in a load: its tools are in the places after the ones of the jobs before, and the chuck is handed on
/// as the options say. A job on its own gets the rack of [`job_rack`].
///
/// When the options carry the places the person gave to the tools (`rack_slots`), the tools are taken from those places and not from the ones the order of
/// the job would give: the places the job goes to (the test pin, those of the tools and the one the chuck comes holding) must each be defined in the machine
/// file and inside what the machine reaches, or the job is refused. That every tool has a place of its own is checked by whoever gives the places (a tool
/// without one is taken from the place the order of the job gives it).
pub fn job_rack_for(
    settings: Option<&MachineSettings>,
    tools: usize,
    options: &JobOptions,
) -> Result<Option<Rack>, RackRefusal> {
    // without the numbers of the tools it cannot be told which of them have no place given: when some may not, the places of every turn are needed
    let unplaced: Vec<usize> = if options.rack_slots.len() < tools {
        (1..=tools).map(|n| options.rack_first + n).collect()
    } else {
        Vec::new()
    };
    checked_rack(settings, tools, options, &unplaced)
}

/// [`job_rack_for`] for a job whose tool numbers are known: each tool goes to the place given to it or to the place of its turn, and every one of those
/// places has to exist and be within reach.
pub fn job_rack_for_tools(
    settings: Option<&MachineSettings>,
    tools: &[u8],
    options: &JobOptions,
) -> Result<Option<Rack>, RackRefusal> {
    let turns: Vec<usize> = tools
        .iter()
        .enumerate()
        .filter(|(_, t)| !options.rack_slots.iter().any(|(slot, _)| slot == *t))
        .map(|(n, _)| options.rack_first + n + 1)
        .collect();
    checked_rack(settings, tools.len(), options, &turns)
}

fn checked_rack(
    settings: Option<&MachineSettings>,
    tools: usize,
    options: &JobOptions,
    turns: &[usize],
) -> Result<Option<Rack>, RackRefusal> {
    if options.rack_slots.is_empty() && options.rack_carry_slot.is_none() {
        let rack = job_rack(settings, tools + options.rack_first)?;
        return Ok(rack.map(|r| {
            r.in_load(
                options.rack_first,
                options.rack_carry_in,
                options.rack_carry_out,
            )
        }));
    }
    let Some(m) = settings else {
        return Ok(None);
    };
    let Some(rack) = rack_of(m) else {
        return Ok(None);
    };
    let reach = rack_reach(m);
    let mut used: Vec<usize> = vec![0];
    used.extend(options.rack_slots.iter().map(|(_, place)| *place));
    used.extend(options.rack_carry_slot);
    used.extend_from_slice(turns);
    if options.rack_carry_in && options.rack_first > 0 && options.rack_carry_slot.is_none() {
        used.push(options.rack_first);
    }
    for &place in &used {
        if place >= rack.places.len() || !rack.defined.get(place).copied().unwrap_or(false) {
            return Err(RackRefusal::Gap(place));
        }
        let (x, y, z) = rack.places[place];
        if !(0.0..=reach.0).contains(&x)
            || !(0.0..=reach.1).contains(&y)
            || !(0.0..=reach.2).contains(&z)
        {
            return Err(RackRefusal::Outside(place));
        }
    }
    check_approach(&rack, reach, used)?;
    Ok(Some(
        rack.in_load(
            options.rack_first,
            options.rack_carry_in,
            options.rack_carry_out,
        )
        .with_slots(options.rack_slots.clone(), options.rack_carry_slot),
    ))
}

/// The values a tool that the table does not give is drilled with. The one place they are written: the screens show these and the plan uses them.
pub fn default_tool(number: u8) -> crate::tools::Tool {
    crate::tools::Tool {
        number,
        extra_stroke_mm: 0.0,
        feed_mm_min: 1000,
        spindle_rpm: 60_000,
    }
}

/// The tools of a job whose spindle speed the control unit cannot give, as `T1: 12000 -> 30000`: it has 16 speeds, from 30000 to 60000 rpm in
/// steps of 2000, and turns at the next one below (at the lowest or the highest outside them).
pub fn spindle_substitutes(asked: &[(u8, u32)]) -> Vec<String> {
    use crate::protocol::latches::{spindle_level, SPINDLE_MIN_RPM, SPINDLE_STEP_RPM};
    asked
        .iter()
        .filter_map(|&(tool, rpm)| {
            let given = SPINDLE_MIN_RPM + u32::from(spindle_level(rpm)) * SPINDLE_STEP_RPM;
            (given != rpm).then(|| format!("T{tool}: {rpm} -> {given}"))
        })
        .collect()
}

/// The warning for tools that run with the cautious defaults: the text of the language, the numbers of the tools and, for each whose line of the table could not be
/// read, that line.
pub fn tool_defaults_message(text: &str, missing: &[u8], bad: &[(usize, String)]) -> String {
    let list = missing
        .iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let mut out = format!("{text} {list}");
    for (line, text) in bad {
        let tool = text
            .split_whitespace()
            .next()
            .and_then(|w| w.parse::<u8>().ok());
        if tool.is_some_and(|n| missing.contains(&n)) {
            out.push_str(&format!(" (line {line}: {text})"));
        }
    }
    out
}

/// What the machine file says about how gently the motors start and how long the spindle takes: `ACCELERATION` (10 for X and Y and 20 for Z in the file as it ships;
/// higher is a harder start, lower is gentler: "if the motors stall at the start of a move, try 5") scales the length of the ramps - with the shipped values the ramps are
/// the ones they were, 5 makes them twice as long - and `SPINDLE START TIME` is the seconds to wait for each 10000 rpm. Not tried on a real machine.
pub fn apply_machine_file(geometry: &mut Geometry, m: &MachineSettings) {
    let scaled = |steps: u32, shipped: u32, accel: u32| -> u32 {
        if accel == 0 {
            return steps;
        }
        ((steps as f64 * shipped as f64 / accel as f64).round() as u32).max(1)
    };
    geometry.ramp_steps = scaled(geometry.ramp_steps, 10, m.accel.0);
    geometry.tuning.z_ramp_steps = scaled(geometry.tuning.z_ramp_steps, 20, m.accel.1);
    if m.spindle_start_time > 0.0 {
        geometry.tuning.spindle_start_ms_per_10000 = (m.spindle_start_time * 1000.0).round() as u32;
    }
}

/// The items that finish a hole: a long Z descent followed by a long ascent. Tells how many holes are done from the item the job has reached.
pub fn hole_end_indexes(items: &[crate::protocol::job::Item]) -> Vec<usize> {
    use crate::protocol::{bits, job::Item};
    let mut ends = Vec::new();
    let mut pending = false;
    for (i, item) in items.iter().enumerate() {
        if let Item::Steps(steps) = item {
            let first = steps.first().map(|x| x.byte);
            if first == Some(bits::Z_POS) && steps.len() >= 100 {
                pending = true;
            } else if first == Some(bits::Z_NEG) && steps.len() >= 100 && pending {
                ends.push(i);
                pending = false;
            }
        } else if matches!(item, Item::Latch(_)) {
            // a descent that ends in a latch is the tool changer's (Z down to open the chuck), not a hole
            pending = false;
        }
    }
    ends
}

/// Copies of the board in a panel: `columns` by `rows`, each `pitch_mm` from the next (the step of the Panelization
/// dialog: the distance from one copy to the next).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub columns: u32,
    pub rows: u32,
    pub pitch_mm: (f64, f64),
    /// Tabs that hold the boards while the outside of the panel is routed; none routes the outside through.
    pub tabs: Option<Tabs>,
}

/// Where the tabs of a side go: spread evenly along it, near its two ends, or together in its middle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabPlacement {
    Even,
    Ends,
    Middle,
}

/// The tabs (notches) that hold the boards of a panel while the outside is routed: on every straight side of a closed path the router lifts for `width_mm`
/// at each tab, so the board stays joined to the panel by a bridge there and is broken out by hand afterwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tabs {
    /// How many tabs each side has.
    pub per_side: u32,
    /// How wide each tab is, along the side.
    pub width_mm: f64,
    pub placement: TabPlacement,
}

impl Tabs {
    /// The places of the tabs of a side, as fractions of its length (from 0 to 1).
    fn fractions(&self, length_mm: f64) -> Vec<f64> {
        let n = self.per_side as usize;
        if n == 0 || length_mm <= 0.0 {
            return Vec::new();
        }
        let w = self.width_mm / length_mm;
        match self.placement {
            TabPlacement::Even => (0..n).map(|k| (k + 1) as f64 / (n + 1) as f64).collect(),
            TabPlacement::Ends => match n {
                1 => vec![0.15],
                _ => (0..n)
                    .map(|k| 0.15 + 0.70 * k as f64 / (n - 1) as f64)
                    .collect(),
            },
            TabPlacement::Middle => (0..n)
                .map(|k| 0.5 + (k as f64 - (n as f64 - 1.0) / 2.0) * 2.0 * w)
                .collect(),
        }
    }
}

/// Cuts the tabs into a closed path: the pieces of the path between the tabs, in the order of the path. A path that is open, or has fewer than four points,
/// or a side too short to hold a tab with some bridge on both sides of it, is left as it is on that side. The piece that ends where the path began is joined to
/// the first one, so the router does not lift there for nothing.
pub fn cut_tabs(points: &[(f64, f64)], tabs: &Tabs) -> Vec<Vec<(f64, f64)>> {
    let closed = points.len() >= 4
        && (points[0].0 - points[points.len() - 1].0).abs() < 1e-9
        && (points[0].1 - points[points.len() - 1].1).abs() < 1e-9;
    // a point or a width that is not a number would make points that are not numbers: the path is left as it is
    let finite =
        points.iter().all(|p| p.0.is_finite() && p.1.is_finite()) && tabs.width_mm.is_finite();
    if !closed || !finite || tabs.per_side == 0 || tabs.width_mm <= 0.0 {
        return vec![points.to_vec()];
    }
    let mut pieces: Vec<Vec<(f64, f64)>> = vec![vec![points[0]]];
    let mut cut_any = false;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let at = |d: f64| (a.0 + (b.0 - a.0) * d / len, a.1 + (b.1 - a.1) * d / len);
        // the gaps of this side, in mm from its start, inside the side with half a tab of bridge at each end
        let mut gaps: Vec<(f64, f64)> = Vec::new();
        if len > 1e-9 {
            for c in tabs.fractions(len) {
                let (g0, g1) = (c * len - tabs.width_mm / 2.0, c * len + tabs.width_mm / 2.0);
                let margin = tabs.width_mm / 2.0;
                if g0 >= margin
                    && g1 <= len - margin
                    && gaps.last().is_none_or(|l| g0 >= l.1 + 1e-9)
                {
                    gaps.push((g0, g1));
                }
            }
        }
        for (g0, g1) in gaps {
            cut_any = true;
            pieces.last_mut().expect("a piece").push(at(g0));
            pieces.push(vec![at(g1)]);
        }
        pieces.last_mut().expect("a piece").push(b);
    }
    if !cut_any {
        // no side is long enough for a tab (a round outline, rounded corners): the tabs are spread along the whole outline instead
        return cut_tabs_along(points, tabs);
    }
    // the last piece ends where the path began: it goes on into the first one
    if pieces.len() > 1 {
        let last = pieces.pop().expect("a piece");
        let first = pieces.remove(0);
        let mut joined = last;
        joined.extend(first.into_iter().skip(1));
        pieces.insert(0, joined);
        // the joined piece starts in the middle of the path: it goes first in the order of the pieces only for the router's sake, so put it where it was (last)
        let joined = pieces.remove(0);
        pieces.push(joined);
    }
    pieces
}

/// As many tabs as four sides would have, evenly along a closed path whatever its sides are; the path is left whole when it is too short to
/// hold them with as much bridge as gap.
fn cut_tabs_along(points: &[(f64, f64)], tabs: &Tabs) -> Vec<Vec<(f64, f64)>> {
    let sides: Vec<f64> = points
        .windows(2)
        .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
        .collect();
    let total: f64 = sides.iter().sum();
    let count = tabs.per_side as usize * 4;
    if total < count as f64 * 2.0 * tabs.width_mm {
        return vec![points.to_vec()];
    }
    let gaps: Vec<(f64, f64)> = (0..count)
        .map(|k| {
            let middle = (k as f64 + 0.5) * total / count as f64;
            (middle - tabs.width_mm / 2.0, middle + tabs.width_mm / 2.0)
        })
        .collect();
    let mut pieces: Vec<Vec<(f64, f64)>> = vec![vec![points[0]]];
    let mut cutting = true;
    let mut gap = 0;
    let mut walked = 0.0;
    for (pair, &len) in points.windows(2).zip(&sides) {
        let (a, b) = (pair[0], pair[1]);
        let at = |d: f64| {
            let t = (d - walked) / len;
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        };
        while gap < gaps.len() && len > 0.0 {
            let (from, to) = gaps[gap];
            if cutting && from <= walked + len {
                pieces.last_mut().expect("a piece").push(at(from));
                cutting = false;
            }
            if !cutting && to <= walked + len {
                pieces.push(vec![at(to)]);
                cutting = true;
                gap += 1;
                continue;
            }
            break;
        }
        if cutting {
            pieces.last_mut().expect("a piece").push(b);
        }
        walked += len;
    }
    // the last piece ends where the path began: it goes on into the first one
    let first = pieces.remove(0);
    if let Some(last) = pieces.last_mut() {
        last.extend(first.into_iter().skip(1));
    }
    pieces
}

/// Which of the paths are the outside of a board: the closed ones whose box does not lie inside the box of another closed path. The tabs of a panel go only on these;
/// the pockets, slots and tracks inside a board are routed whole.
pub fn outer_paths(paths: &[&[(f64, f64)]]) -> Vec<bool> {
    let boxes: Vec<Option<(f64, f64, f64, f64)>> = paths
        .iter()
        .map(|p| {
            let closed = p.len() >= 4
                && (p[0].0 - p[p.len() - 1].0).abs() < 1e-9
                && (p[0].1 - p[p.len() - 1].1).abs() < 1e-9;
            closed.then(|| {
                p.iter()
                    .fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, &(x, y)| {
                        (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y))
                    })
            })
        })
        .collect();
    (0..boxes.len())
        .map(|i| {
            let Some(b) = boxes[i] else { return false };
            !boxes.iter().enumerate().any(|(j, other)| {
                j != i
                    && other.is_some_and(|c| {
                        c != b && c.0 <= b.0 && c.1 <= b.1 && c.2 >= b.2 && c.3 >= b.3
                    })
            })
        })
        .collect()
}

/// What the main form and the Panelization dialog add to a job.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JobOptions {
    /// First and last vector to do, counted from 1 in the order of the file; 0 for no limit.
    pub from: usize,
    pub to: usize,
    /// The working area in mm (the clip): vectors that end outside it are left out.
    pub clip_mm: Option<(f64, f64)>,
    pub panel: Option<Panel>,
    /// The job stops at the operator's dialogs (tool change, spindle start) even in the simulation, as the original does.
    pub ask_operator: bool,
    /// How many of the first holes (or paths) of the job, in the order the machine does them, are already done: a job that went on after a stop leaves them out.
    pub skip: usize,
    /// The tools (drills, or pens of the router) that are switched off: their holes and paths are left out of the job.
    pub skip_tools: Vec<u8>,
    /// A hole that repeats the place of an earlier hole of the same tool is left out of the job (off: every hole of the file is drilled, as the file says).
    pub skip_duplicates: bool,
    /// The height map of the table: the holes are drilled to the same depth into the board wherever the table is high or low.
    pub table: Option<eh3d_levelling::HeightMap>,
    /// The tool changer, when the job is one of several that share a load of the rack (the drilling and then the routing): how many places the tools of the
    /// jobs before it take, whether the chuck comes from the job before holding its last tool, and whether this job leaves its last tool in the chuck for the next.
    pub rack_first: usize,
    pub rack_carry_in: bool,
    pub rack_carry_out: bool,
    /// The place of each tool of this job in the rack, when the person said where each one is: the tool number and its place. Empty: the tools are taken from the
    /// places the order of the job gives them, as a job without an assignment always did.
    pub rack_slots: Vec<(u8, usize)>,
    /// The place the last tool of the job before is in, when the chuck comes holding it (`rack_carry_in`).
    pub rack_carry_slot: Option<usize>,
}

/// The first and the last vector (counted from 1) that a job takes: `from` is at least 1 and a `to` of 0 means up to the end. Shared by the drilling and the routing.
pub fn vector_range(opts: &JobOptions) -> (usize, usize) {
    eh3d_bungard_formats::selection::vector_range(opts.from, opts.to)
}

/// Where each copy of the board goes on the panel, as the shift of its corner in mm (one copy with no shift when the panel is not asked for or has one place). The rule is the
/// one of `eh3d_bungard_formats::selection`, shared by every program that plans a job.
pub fn panel_offsets(opts: &JobOptions) -> Vec<(f64, f64)> {
    match opts.panel {
        Some(p) => eh3d_bungard_formats::selection::panel_offsets(p.columns, p.rows, p.pitch_mm),
        None => vec![(0.0, 0.0)],
    }
}

/// Whether every point falls inside the working area once the offset of the machine file is added (see `eh3d_bungard_formats::selection::inside_work_area`).
pub fn inside_work_area(
    clip_mm: Option<(f64, f64)>,
    offset_mm: (f64, f64),
    points: impl IntoIterator<Item = (f64, f64)>,
) -> bool {
    eh3d_bungard_formats::selection::inside_work_area(clip_mm, offset_mm, points)
}

/// The holes of a job: the vectors the form asks for, ordered, copied over the panel and clipped to the working area.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub holes: Vec<crate::protocol::job::JobHole>,
    /// Holes left out because they fall outside the working area.
    pub skipped: usize,
    /// Holes left out because they repeat the place of an earlier hole of the same tool (only when `skip_duplicates` is on).
    pub duplicates: usize,
}

/// Picks and orders the holes of `file` for a job. Coordinates are scaled, and the offset decides what falls outside the
/// working area; the holes returned are in file coordinates (the job planner adds the offset itself).
pub fn select_holes(
    file: &DrillFile,
    sorting: Sorting,
    opts: &JobOptions,
    unit_mm: f64,
    scale: (f64, f64),
    offset_mm: (f64, f64),
) -> Selection {
    use crate::protocol::job::JobHole;
    // the vectors asked for, in the order of the file
    let (first, last) = vector_range(opts);
    let kept: Vec<Hole> = file
        .holes
        .iter()
        .enumerate()
        .filter(|(i, _)| (first..=last).contains(&(i + 1)))
        .filter(|(_, h)| !opts.skip_tools.contains(&h.tool))
        .map(|(_, h)| h.clone())
        .collect();
    let (kept, duplicates) = if opts.skip_duplicates {
        without_duplicates(&kept)
    } else {
        (kept, 0)
    };
    let mut tools: Vec<u8> = Vec::new();
    for h in &kept {
        if !tools.contains(&h.tool) {
            tools.push(h.tool);
        }
    }
    let sub = DrillFile {
        holes: kept,
        tools,
        diameters: Vec::new(),
        metric: file.metric,
        ..Default::default()
    };
    let ordered = sort_holes(&sub, sorting);
    let base: Vec<JobHole> = ordered
        .iter()
        .map(|h| JobHole {
            tool: h.tool,
            x_mm: h.x_mil as f64 * unit_mm * scale.0,
            y_mm: h.y_mil as f64 * unit_mm * scale.1,
        })
        .collect();
    let copies = panel_offsets(opts);
    let mut out = Vec::with_capacity(base.len() * copies.len());
    let mut skipped = 0;
    // one tool after the other (the tool changes are the operator's), every copy of its holes in turn
    let mut i = 0;
    while i < base.len() {
        let mut j = i;
        while j < base.len() && base[j].tool == base[i].tool {
            j += 1;
        }
        for &(dx, dy) in &copies {
            for h in &base[i..j] {
                let moved = JobHole {
                    tool: h.tool,
                    x_mm: h.x_mm + dx,
                    y_mm: h.y_mm + dy,
                };
                if inside_work_area(
                    opts.clip_mm,
                    offset_mm,
                    std::iter::once((moved.x_mm, moved.y_mm)),
                ) {
                    out.push(moved);
                } else {
                    skipped += 1;
                }
            }
        }
        i = j;
    }
    out.drain(..opts.skip.min(out.len()));
    Selection {
        holes: out,
        skipped,
        duplicates,
    }
}

/// Why a height map cannot be used for the holes of a job.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LevelProblem {
    /// The map has no height at this point (mm of the machine): the work starts there or a hole is there.
    Uncovered { x_mm: f64, y_mm: f64 },
    /// The map asks more correction of Z at this point than the machine file allows (`level_max_lift_mm`).
    TooBig { x_mm: f64, y_mm: f64, lift_mm: f64 },
}

/// The correction of Z of each hole on a table that was measured: the height of the table under it less the height where the work starts (`offset_mm`). With no map
/// there is none (an empty list). A map with no height where the work starts or under a hole is refused instead of drilling flat without a word, and so is a correction
/// that is not a number or is larger than `max_lift_mm`.
pub fn hole_lifts(
    table: Option<&eh3d_levelling::HeightMap>,
    offset_mm: (f64, f64),
    holes: &[crate::protocol::job::JobHole],
    max_lift_mm: f64,
) -> Result<Vec<f64>, LevelProblem> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    if holes.is_empty() {
        return Ok(Vec::new());
    }
    let height = |x_mm: f64, y_mm: f64| {
        table
            .height_at(x_mm, y_mm)
            .ok_or(LevelProblem::Uncovered { x_mm, y_mm })
    };
    let reference = height(offset_mm.0, offset_mm.1)?;
    holes
        .iter()
        .map(|h| {
            let (x_mm, y_mm) = (h.x_mm + offset_mm.0, h.y_mm + offset_mm.1);
            let lift_mm = height(x_mm, y_mm)? - reference;
            if lift_mm.is_finite() && max_lift_mm.is_finite() && lift_mm.abs() <= max_lift_mm {
                Ok(lift_mm)
            } else {
                Err(LevelProblem::TooBig {
                    x_mm,
                    y_mm,
                    lift_mm,
                })
            }
        })
        .collect()
}

#[cfg(test)]
mod tab_tests {
    use super::*;

    fn rectangle(w: f64, h: f64) -> Vec<(f64, f64)> {
        vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)]
    }

    fn length(p: &[(f64, f64)]) -> f64 {
        p.windows(2)
            .map(|s| (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1))
            .sum()
    }

    #[test]
    fn only_the_outside_of_a_board_is_an_outer_path() {
        let outline = rectangle(100.0, 50.0);
        let pocket: Vec<(f64, f64)> = vec![
            (10.0, 10.0),
            (30.0, 10.0),
            (30.0, 20.0),
            (10.0, 20.0),
            (10.0, 10.0),
        ];
        let open = vec![(1.0, 1.0), (60.0, 2.0)];
        let other_board: Vec<(f64, f64)> = rectangle(100.0, 50.0)
            .into_iter()
            .map(|(x, y)| (x + 120.0, y))
            .collect();
        let flags = outer_paths(&[&outline, &pocket, &open, &other_board]);
        assert_eq!(flags, vec![true, false, false, true]);
        assert!(outer_paths(&[]).is_empty());
    }

    #[test]
    fn two_tabs_on_each_side_of_a_rectangle_leave_eight_pieces_and_take_their_width_away() {
        let tabs = Tabs {
            per_side: 2,
            width_mm: 4.0,
            placement: TabPlacement::Even,
        };
        let pieces = cut_tabs(&rectangle(100.0, 50.0), &tabs);
        assert_eq!(pieces.len(), 8);
        let total: f64 = pieces.iter().map(|p| length(p)).sum();
        assert!((total - (300.0 - 8.0 * 4.0)).abs() < 1e-6, "{total}");
        // no point of any piece is inside a gap of the bottom side (the first tab is at a third of 100 mm)
        for p in &pieces {
            for &(x, y) in p {
                if y == 0.0 {
                    let (g0, g1) = (100.0 / 3.0 - 2.0, 100.0 / 3.0 + 2.0);
                    assert!(x <= g0 + 1e-6 || x >= g1 - 1e-6, "{x}");
                }
            }
        }
        // the pieces are in the order of the path, and the one that crosses the start is whole
        let around = pieces
            .iter()
            .find(|p| p.contains(&(0.0, 0.0)))
            .expect("the start");
        assert!(around.len() >= 3);
    }

    #[test]
    fn the_tabs_are_where_the_placement_says() {
        let r = rectangle(120.0, 80.0);
        for (placement, per_side) in [
            (TabPlacement::Even, 3),
            (TabPlacement::Ends, 2),
            (TabPlacement::Middle, 1),
            (TabPlacement::Middle, 2),
        ] {
            let tabs = Tabs {
                per_side,
                width_mm: 3.0,
                placement,
            };
            let pieces = cut_tabs(&r, &tabs);
            assert_eq!(
                pieces.len(),
                4 * per_side as usize,
                "{placement:?} {per_side}"
            );
        }
        // near the ends: the first tab of the bottom side is at 15 % of 120 mm = 18 mm
        let tabs = Tabs {
            per_side: 1,
            width_mm: 4.0,
            placement: TabPlacement::Ends,
        };
        let pieces = cut_tabs(&r, &tabs);
        assert!(pieces
            .iter()
            .any(|p| p.iter().any(|q| (q.0 - 16.0).abs() < 1e-6 && q.1 == 0.0)));
        assert!(pieces
            .iter()
            .any(|p| p.iter().any(|q| (q.0 - 20.0).abs() < 1e-6 && q.1 == 0.0)));
    }

    #[test]
    fn a_path_with_a_point_or_a_tab_width_that_is_not_a_number_is_left_alone() {
        let tabs = Tabs {
            per_side: 1,
            width_mm: 4.0,
            placement: TabPlacement::Even,
        };
        for bad in [f64::INFINITY, f64::NAN, f64::NEG_INFINITY] {
            let mut path = rectangle(100.0, 50.0);
            path[1].0 = bad;
            assert_eq!(cut_tabs(&path, &tabs).len(), 1);
            let whole = rectangle(100.0, 50.0);
            let wide = Tabs {
                width_mm: bad,
                ..tabs
            };
            assert_eq!(cut_tabs(&whole, &wide), vec![whole.clone()]);
        }
        // the same path with finite numbers is cut
        assert_eq!(cut_tabs(&rectangle(100.0, 50.0), &tabs).len(), 4);
    }

    #[test]
    fn a_side_too_short_for_a_tab_and_a_path_that_is_not_closed_are_left_alone() {
        let tabs = Tabs {
            per_side: 1,
            width_mm: 10.0,
            placement: TabPlacement::Even,
        };
        // 12 mm sides cannot hold a 10 mm tab with half a tab of bridge at each end
        let small = rectangle(12.0, 12.0);
        assert_eq!(cut_tabs(&small, &tabs), vec![small.clone()]);
        // a side of 40 mm can, the short ones cannot
        let long = rectangle(40.0, 12.0);
        assert_eq!(cut_tabs(&long, &tabs).len(), 2);
        let open = vec![(0.0, 0.0), (50.0, 0.0), (50.0, 50.0)];
        assert_eq!(cut_tabs(&open, &tabs), vec![open.clone()]);
        let none = Tabs {
            per_side: 0,
            ..tabs
        };
        assert_eq!(cut_tabs(&long, &none), vec![long.clone()]);
    }
}

#[cfg(test)]
mod repeated_hole_tests {
    use super::*;
    use crate::protocol::job::JobHole;

    fn hole(tool: u8, x: i32, y: i32) -> Hole {
        Hole {
            tool,
            x_mil: x,
            y_mil: y,
        }
    }

    fn file(holes: Vec<Hole>) -> DrillFile {
        let mut tools: Vec<u8> = Vec::new();
        for h in &holes {
            if !tools.contains(&h.tool) {
                tools.push(h.tool);
            }
        }
        DrillFile {
            holes,
            tools,
            ..Default::default()
        }
    }

    #[test]
    fn a_hole_at_the_place_of_an_earlier_hole_of_the_same_tool_is_a_repeat() {
        let holes = vec![
            hole(1, 100, 100),
            hole(1, 200, 100),
            hole(1, 100, 100),
            hole(2, 100, 100),
            hole(1, 100, 100),
        ];
        assert_eq!(duplicate_holes(&holes), 2);
        let (kept, dropped) = without_duplicates(&holes);
        assert_eq!(dropped, 2);
        assert_eq!(
            kept.iter()
                .map(|h| (h.tool, h.x_mil, h.y_mil))
                .collect::<Vec<_>>(),
            [(1, 100, 100), (1, 200, 100), (2, 100, 100)]
        );
        assert_eq!(duplicate_holes(&[]), 0);
        assert_eq!(without_duplicates(&[]).1, 0);
        // a hole one mil away is another hole
        assert_eq!(duplicate_holes(&[hole(1, 5, 5), hole(1, 6, 5)]), 0);
    }

    #[test]
    fn the_job_leaves_the_repeats_out_only_when_asked_and_counts_them() {
        let f = file(vec![
            hole(1, 1000, 1000),
            hole(1, 2000, 1000),
            hole(1, 1000, 1000),
            hole(2, 1000, 1000),
        ]);
        let as_is = select_holes(
            &f,
            Sorting::None,
            &JobOptions::default(),
            MIL_MM,
            (1.0, 1.0),
            (0.0, 0.0),
        );
        assert_eq!((as_is.holes.len(), as_is.duplicates), (4, 0));
        let opts = JobOptions {
            skip_duplicates: true,
            ..Default::default()
        };
        let cut = select_holes(&f, Sorting::None, &opts, MIL_MM, (1.0, 1.0), (0.0, 0.0));
        assert_eq!((cut.holes.len(), cut.duplicates), (3, 1));
        // the vectors asked for are counted in the file, before the repeats go: vector 3 alone is the repeat of vector 1 and is its own first hole there
        let third = JobOptions {
            from: 3,
            to: 3,
            skip_duplicates: true,
            ..Default::default()
        };
        let one = select_holes(&f, Sorting::None, &third, MIL_MM, (1.0, 1.0), (0.0, 0.0));
        assert_eq!((one.holes.len(), one.duplicates), (1, 0));
    }

    #[test]
    fn a_sorting_is_read_from_its_name_and_the_name_reads_back() {
        for s in [
            Sorting::None,
            Sorting::XFirst,
            Sorting::YFirst,
            Sorting::Special,
        ] {
            assert_eq!(Sorting::parse(s.name()), Some(s));
        }
        assert_eq!(Sorting::parse(" Meander "), Some(Sorting::Special));
        assert_eq!(Sorting::parse("Y-First"), Some(Sorting::YFirst));
        assert_eq!(Sorting::parse("file"), Some(Sorting::None));
        assert_eq!(Sorting::parse("shortest"), None);
        assert_eq!(Sorting::parse(""), None);
    }

    #[test]
    fn each_tool_has_its_holes_and_the_travel_between_them() {
        let jh = |tool: u8, x: f64, y: f64| JobHole {
            tool,
            x_mm: x,
            y_mm: y,
        };
        let holes = [
            jh(3, 0.0, 0.0),
            jh(3, 3.0, 4.0),
            jh(3, 3.0, 10.0),
            jh(1, 50.0, 50.0),
            jh(1, 50.0, 60.0),
        ];
        let lines = tool_lines(&holes);
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].tool, lines[0].holes), (3, 3));
        assert!(
            (lines[0].travel_mm - 11.0).abs() < 1e-9,
            "{}",
            lines[0].travel_mm
        );
        assert_eq!((lines[1].tool, lines[1].holes), (1, 2));
        assert!((lines[1].travel_mm - 10.0).abs() < 1e-9);
        assert!(tool_lines(&[]).is_empty());
        // a tool that comes back later keeps counting from where it stopped
        let back = tool_lines(&[jh(1, 0.0, 0.0), jh(2, 9.0, 9.0), jh(1, 0.0, 6.0)]);
        assert_eq!((back[0].holes, back[0].travel_mm), (2, 6.0));
    }
}

#[cfg(test)]
mod selection_helper_tests {
    use super::*;

    #[test]
    fn the_range_of_vectors_starts_at_one_and_zero_means_to_the_end() {
        let none = JobOptions::default();
        assert_eq!(vector_range(&none), (1, usize::MAX));
        let some = JobOptions {
            from: 3,
            to: 7,
            ..Default::default()
        };
        assert_eq!(vector_range(&some), (3, 7));
    }

    #[test]
    fn a_panel_of_one_place_is_one_copy_and_a_grid_goes_row_by_row() {
        assert_eq!(panel_offsets(&JobOptions::default()), vec![(0.0, 0.0)]);
        let grid = JobOptions {
            panel: Some(Panel {
                columns: 2,
                rows: 2,
                pitch_mm: (10.0, 20.0),
                tabs: None,
            }),
            ..Default::default()
        };
        assert_eq!(
            panel_offsets(&grid),
            vec![(0.0, 0.0), (10.0, 0.0), (0.0, 20.0), (10.0, 20.0)]
        );
    }

    #[test]
    fn the_working_area_takes_the_offset_into_account_and_all_the_points() {
        let area = Some((100.0, 50.0));
        assert!(inside_work_area(None, (0.0, 0.0), [(1e9, 1e9)]));
        assert!(inside_work_area(
            area,
            (0.0, 0.0),
            [(0.0, 0.0), (100.0, 50.0)]
        ));
        assert!(!inside_work_area(area, (1.0, 0.0), [(100.0, 50.0)]));
        assert!(!inside_work_area(
            area,
            (0.0, 0.0),
            [(5.0, 5.0), (5.0, -0.1)]
        ));
        assert!(inside_work_area(area, (10.0, 5.0), [(90.0, 45.0)]));
    }
}
