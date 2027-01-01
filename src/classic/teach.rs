// =============================================================================
// EH3D-DRILLPRO - src/classic/teach.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The Offset button of the classic screens: "Delete old offset?", the Offset Teach window (the head is moved by hand in
//! steps of 1, 10, 100 or 1000 mil, a mil being 0.001 inch) and the Teach-In mode that records positions into a file.
//!
//! Ok copies the position reached into the Offset fields of the main screen. In the original the machine homes before
//! the window opens and again when Ok is pressed; here the engine moves the machine ([`ClassicEngine::jog`]).

use super::dialogs::{Dialog, Flow};
use super::*;
use crate::config::CoordUnit;

/// One mil (0.001 inch) in millimetres: the step of the machine.
const MIL_MM: f64 = 0.0254;
/// The steps the radio group offers, in mil.
const STEPS: [i32; 4] = [1, 10, 100, 1000];

/// The controls of the Offset Teach window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TeachBtn {
    /// Y positive.
    Left,
    /// X negative.
    Back,
    /// X positive.
    Forw,
    /// Y negative.
    Right,
    Up,
    Down,
    Teach,
    Abort,
    Ok,
    PlusPos,
    MinusPos,
    Mod,
    /// A step of the radio group (index into [`STEPS`]).
    Step(usize),
}

pub(crate) struct TeachDlg {
    /// Position of the head in mil from the home of X and Y; Z in mil below its top.
    x: i32,
    y: i32,
    z: i32,
    step: usize,
    /// Teach-In mode: the positions are relative to `origin` and `+ Pos` records them.
    teach: bool,
    origin: (i32, i32),
    points: Vec<(i32, i32)>,
    tool: u8,
    /// Depth of Z in mm.
    max_z: f64,
    /// Reach of X and Y in mm (the clip of the machine): the head never leaves 0..reach.
    reach: (f64, f64),
    /// A move was stopped: where the head is is no longer known.
    stopped: bool,
}

impl TeachDlg {
    fn mm(v: i32) -> f64 {
        v as f64 * MIL_MM
    }

    fn z_limit(&self) -> i32 {
        (self.max_z / MIL_MM).floor() as i32
    }

    fn reach_mil(&self) -> (i32, i32) {
        (
            (self.reach.0 / MIL_MM).floor() as i32,
            (self.reach.1 / MIL_MM).floor() as i32,
        )
    }

    fn jog(&mut self, dx: i32, dy: i32, dz: i32) {
        let (rx, ry) = self.reach_mil();
        self.x = (self.x + dx).clamp(0, rx.max(0));
        self.y = (self.y + dy).clamp(0, ry.max(0));
        self.z = (self.z + dz).clamp(0, self.z_limit());
    }

    fn relative(&self) -> (i32, i32) {
        if self.teach {
            (self.x - self.origin.0, self.y - self.origin.1)
        } else {
            (self.x, self.y)
        }
    }
}

impl<E: ClassicEngine> ClassicApp<E> {
    // ------------------------------------------------------------------------------------------ Delete old offset?

    /// The Offset button: asks whether the old offset goes, then opens the window.
    pub(crate) fn open_offset(&mut self) -> Dialog {
        Dialog::OffsetAsk { yes: true }
    }

    pub(crate) fn offset_ask_key(&mut self, yes: &mut bool, input: Input) -> Flow {
        let hot_yes = self.hot(CText::BYes);
        let hot_no = self.hot(CText::BNo);
        match input {
            Input::Enter => self.offset_answer(*yes),
            Input::Esc => Flow::Close,
            Input::Left | Input::Right | Input::Up | Input::Down | Input::Tab | Input::BackTab => {
                *yes = !*yes;
                Flow::Stay
            }
            Input::Char(c) | Input::Alt(c) => {
                let c = self.lang().hot_key(c);
                if Some(c) == hot_yes {
                    self.offset_answer(true)
                } else if Some(c) == hot_no {
                    self.offset_answer(false)
                } else {
                    Flow::Stay
                }
            }
            _ => Flow::Stay,
        }
    }

    pub(crate) fn offset_ask_click(&mut self, act: Act) -> Flow {
        match act {
            Act::Dlg(Dlg::Yes) => self.offset_answer(true),
            Act::Dlg(Dlg::No) => self.offset_answer(false),
            _ => Flow::Stay,
        }
    }

    /// Yes deletes the old offset (the window starts at home); No starts at the offset the form has.
    fn offset_answer(&mut self, delete: bool) -> Flow {
        // how the last window ended is told before a new one takes its place
        if let Some(told) = self.take_teach_failure() {
            return Flow::to(told);
        }
        let (x, y) = if delete {
            (0, 0)
        } else {
            (
                (self.form.offset.0 / MIL_MM).round() as i32,
                (self.form.offset.1 / MIL_MM).round() as i32,
            )
        };
        let max_z = self.engine.settings().map_or(37.3, |m| m.z_max_depth_mm);
        let reach = self.engine.settings().map_or((495.0, 325.0), |m| m.clip_mm);
        // the window starts where the head will be: within the table, and on a real machine the head is taken there after it has homed
        let mil = |v: i32, top: f64| v.clamp(0, ((top / MIL_MM).floor() as i32).max(0));
        let (x, y) = (mil(x, reach.0), mil(y, reach.1));
        self.engine
            .teach_begin_at((TeachDlg::mm(x), TeachDlg::mm(y)));
        Flow::to(Dialog::Teach(Box::new(TeachDlg {
            x,
            y,
            z: 0,
            step: STEPS.len() - 1,
            teach: false,
            origin: (0, 0),
            points: Vec::new(),
            tool: 1,
            max_z,
            reach,
            stopped: false,
        })))
    }

    /// The failure of a hand session whose window was left, told once: the machine goes home after the window closes, and a stop
    /// asked for in it may not have left.
    pub(super) fn take_teach_failure(&mut self) -> Option<Dialog> {
        if !self.teach_left {
            return None;
        }
        match self.engine.teach_state() {
            Some(crate::runner::TeachState::Failed(why)) => {
                self.teach_left = false;
                Some(Dialog::Message(why))
            }
            Some(crate::runner::TeachState::Homing | crate::runner::TeachState::Ready) => None,
            Some(crate::runner::TeachState::Finished) | None => {
                self.teach_left = false;
                None
            }
        }
    }

    // ------------------------------------------------------------------------------------------ the window

    pub(crate) fn teach_key(&mut self, t: &mut TeachDlg, input: Input) -> Flow {
        let btn = match input {
            Input::Up => Some(TeachBtn::Left),
            Input::Down => Some(TeachBtn::Right),
            Input::Left => Some(TeachBtn::Back),
            Input::Right => Some(TeachBtn::Forw),
            Input::PageUp => Some(TeachBtn::Up),
            Input::PageDown => Some(TeachBtn::Down),
            Input::Enter => Some(TeachBtn::Ok),
            Input::Esc => Some(TeachBtn::Abort),
            Input::Char(c) | Input::Alt(c) => self.teach_char(t, c),
            _ => None,
        };
        match btn {
            Some(b) => self.teach_press(t, b),
            None => Flow::Stay,
        }
    }

    fn teach_char(&self, t: &TeachDlg, c: char) -> Option<TeachBtn> {
        let key = fold_key(c);
        let c = self.lang().hot_key(c);
        if let Some(d) = key.to_digit(10) {
            return (1..=4).contains(&d).then(|| TeachBtn::Step(d as usize - 1));
        }
        let hot = |k: CText| self.hot(k) == Some(c);
        Some(match key {
            'e' => TeachBtn::Left,
            's' => TeachBtn::Back,
            'd' => TeachBtn::Forw,
            'x' => TeachBtn::Right,
            'r' => TeachBtn::Up,
            'c' => TeachBtn::Down,
            '+' | '=' => TeachBtn::PlusPos,
            '-' => TeachBtn::MinusPos,
            _ if hot(CText::BTeach) => TeachBtn::Teach,
            _ if hot(CText::BAbort) => TeachBtn::Abort,
            _ if hot(CText::BOk) => TeachBtn::Ok,
            _ if t.teach && hot(CText::BMod) => TeachBtn::Mod,
            _ => return None,
        })
    }

    pub(crate) fn teach_click(&mut self, t: &mut TeachDlg, act: Act) -> Flow {
        match act {
            Act::Teach(b) => self.teach_press(t, b),
            _ => Flow::Stay,
        }
    }

    fn teach_press(&mut self, t: &mut TeachDlg, b: TeachBtn) -> Flow {
        let n = STEPS[t.step];
        match b {
            TeachBtn::Left => self.teach_jog(t, 0, n, 0),
            TeachBtn::Right => self.teach_jog(t, 0, -n, 0),
            TeachBtn::Forw => self.teach_jog(t, n, 0, 0),
            TeachBtn::Back => self.teach_jog(t, -n, 0, 0),
            TeachBtn::Up => self.teach_jog(t, 0, 0, -n),
            TeachBtn::Down => self.teach_jog(t, 0, 0, n),
            TeachBtn::Step(i) => t.step = i,
            TeachBtn::Teach => {
                t.teach = true;
                t.origin = (t.x, t.y);
                t.points.clear();
            }
            TeachBtn::PlusPos if t.teach && !t.stopped => t.points.push(t.relative()),
            TeachBtn::MinusPos if t.teach => {
                t.points.pop();
            }
            TeachBtn::Mod if t.teach && !t.stopped => {
                let here = t.relative();
                if let Some(last) = t.points.last_mut() {
                    *last = here;
                }
            }
            // a head that moves is stopped first; the window is closed by the next press
            TeachBtn::Abort if self.engine.teach_stop() => t.stopped = true,
            TeachBtn::Abort if !t.teach => return Flow::Close,
            TeachBtn::Ok => return self.teach_ok(t),
            _ => {}
        }
        Flow::Stay
    }

    fn teach_jog(&mut self, t: &mut TeachDlg, dx: i32, dy: i32, dz: i32) {
        if t.stopped {
            return;
        }
        let before = (t.x, t.y, t.z);
        t.jog(dx, dy, dz);
        // the machine follows by what the position really moved; a move it does not take is not counted
        let moved = (t.x - before.0, t.y - before.1, t.z - before.2);
        if moved != (0, 0, 0) && !self.engine.jog_now(moved.0, moved.1, moved.2) {
            (t.x, t.y, t.z) = before;
        }
    }

    /// Ok: in Teach-In mode the file is offered; otherwise the position becomes the Offset of the form.
    fn teach_ok(&mut self, t: &mut TeachDlg) -> Flow {
        if t.teach {
            let copy = TeachDlg {
                points: t.points.clone(),
                ..*t
            };
            return Flow::to(Dialog::TeachWrite {
                yes: true,
                teach: Box::new(copy),
            });
        }
        // a position the head did not reach is never made the offset
        let failed = matches!(
            self.engine.teach_state(),
            Some(crate::runner::TeachState::Failed(_))
        );
        if !t.teach && !t.stopped && !failed {
            let round = |mil: i32| (TeachDlg::mm(mil) * 100.0).round() / 100.0;
            self.form.offset = (round(t.x), round(t.y));
            self.apply_form();
            self.dirty = true;
        }
        Flow::Close
    }

    // ------------------------------------------------------------------------------------------ Write Teach-In file?

    pub(crate) fn teach_write_key(
        &mut self,
        yes: &mut bool,
        teach: &TeachDlg,
        input: Input,
    ) -> Flow {
        let hot_yes = self.hot(CText::BYes);
        let hot_no = self.hot(CText::BNo);
        match input {
            Input::Enter => self.teach_write_answer(*yes, teach),
            Input::Esc => Flow::Close,
            Input::Left | Input::Right | Input::Up | Input::Down | Input::Tab | Input::BackTab => {
                *yes = !*yes;
                Flow::Stay
            }
            Input::Char(c) | Input::Alt(c) => {
                let c = self.lang().hot_key(c);
                if Some(c) == hot_yes {
                    self.teach_write_answer(true, teach)
                } else if Some(c) == hot_no {
                    Flow::Close
                } else {
                    Flow::Stay
                }
            }
            _ => Flow::Stay,
        }
    }

    pub(crate) fn teach_write_click(&mut self, teach: &TeachDlg, act: Act) -> Flow {
        match act {
            Act::Dlg(Dlg::Yes) => self.teach_write_answer(true, teach),
            Act::Dlg(Dlg::No) => Flow::Close,
            _ => Flow::Stay,
        }
    }

    fn teach_write_answer(&mut self, yes: bool, teach: &TeachDlg) -> Flow {
        if !yes {
            return Flow::Close;
        }
        let path = self.engine.dir().join("TEACH.NCD");
        let msg = match std::fs::write(&path, self.teach_file(teach)) {
            Ok(()) => format!("{} TEACH.NCD", self.t(CText::Saved)),
            Err(e) => format!("{}: {e}", self.t(CText::ErrWrite)),
        };
        Flow::to(Dialog::Message(msg))
    }

    /// The Teach-In file: a title line, then the holes in the unit of the configuration (a drill file this program
    /// reads again).
    fn teach_file(&self, t: &TeachDlg) -> String {
        let unit = self
            .engine
            .settings()
            .map_or(CoordUnit::Mil, |m| m.unit)
            .mm();
        let mut out = String::from("BUNGARD CCD TEACH-IN FILE\r\n%\r\n");
        // whole mils are declared (`ncd::MILS_DECLARATION`), so the file is read again without a choice; another coordinate unit of the machine cannot be declared
        if (unit - CoordUnit::Mil.mm()).abs() < 1e-12 {
            out.push_str(&crate::ncd::MILS_DECLARATION.replace('\n', "\r\n"));
        }
        out.push_str(&format!("T{:02}\r\n", t.tool));
        for (x, y) in &t.points {
            let u = |mil: i32| (TeachDlg::mm(mil) / unit).round() as i64;
            out.push_str(&format!("X{}Y{}\r\n", u(*x), u(*y)));
        }
        out.push_str("M30\r\n");
        out
    }

    // ------------------------------------------------------------------------------------------ drawing

    pub(crate) fn render_teach(&self, s: &mut Screen, t: &TeachDlg) {
        window(s, 5, 1, 70, 21, "", false);
        label(s, 9, 3, self.t(CText::TeachTitle));
        let (rx, ry) = t.relative();
        label(s, 52, 3, &format!("X: {:06.2}", TeachDlg::mm(rx)));
        label(s, 52, 4, &format!("Y: {:06.2}", TeachDlg::mm(ry)));
        label(
            s,
            51,
            5,
            &format!("(Z:{:>7.2})", t.max_z - TeachDlg::mm(t.z)),
        );
        for y in 3..=5 {
            s.put(62, y, '\u{2502}', INK, GREY);
        }
        label(s, 64, 4, "mm");
        label(s, 37, 6, "Y");
        label(s, 51, 9, "X");
        label(s, 66, 7, "Z");
        s.text(
            28,
            10,
            "\u{2500}\u{2500}\u{2500}\u{2502}\u{2500}\u{2500}\u{2500}",
            INK,
            GREY,
        );

        let word = |k: CText| self.t(k);
        let moves = [
            (24, 7, 14, "E (8)", CText::TeachLeft, TeachBtn::Left),
            (11, 10, 14, "S (4)", CText::TeachBack, TeachBtn::Back),
            (37, 10, 14, "D (6)", CText::TeachForw, TeachBtn::Forw),
            (24, 13, 14, "X (2)", CText::TeachRight, TeachBtn::Right),
            (56, 8, 13, "R (9)", CText::TeachUp, TeachBtn::Up),
            (56, 12, 13, "C (3)", CText::TeachDown, TeachBtn::Down),
        ];
        for (x, y, w, key, text, b) in moves {
            // the letter is the hot key: it is written with the marker the buttons understand
            let (letter, rest) = key.split_at(1);
            let caption = format!("~{letter}~{rest} {}", word(text));
            button(s, x, y, w, &caption, false, true);
            self.hit(x, y, w + 1, 2, Act::Teach(b));
        }

        match self.engine.teach_state() {
            // a failure comes before "stopped": a stop that did not leave must not read as one that did
            Some(crate::runner::TeachState::Failed(e)) => {
                let lines = crate::texts::failure_lines(self.lang(), &e, 41, 2);
                for (row, line) in lines.iter().enumerate() {
                    label(s, 9, 4 + row, line);
                }
            }
            _ if t.stopped => {
                let line = crate::texts::tr(self.lang(), crate::texts::Text::Stopped);
                label(s, 9, 20, line);
            }
            Some(crate::runner::TeachState::Homing) => {
                label(s, 9, 20, self.t(CText::HomingXy));
            }
            _ => {}
        }
        label(s, 10, 15, self.t(CText::TeachMil));
        let rows: Vec<String> = STEPS.iter().map(|n| format!("{n:>4}")).collect();
        radio_group(s, 10, 16, 13, &rows, t.step, false);
        for (i, _) in STEPS.iter().enumerate() {
            s.text(21, 16 + i, &(i + 1).to_string(), HOT, CYAN);
            self.hit(10, 16 + i, 13, 1, Act::Teach(TeachBtn::Step(i)));
        }

        button(s, 56, 15, 13, self.t(CText::BTeach), false, true);
        self.hit(56, 15, 14, 2, Act::Teach(TeachBtn::Teach));
        button(s, 56, 17, 13, self.t(CText::BAbort), false, !t.teach);
        if !t.teach {
            self.hit(56, 17, 14, 2, Act::Teach(TeachBtn::Abort));
        }
        button(s, 56, 19, 13, self.t(CText::BOk), !t.teach, true);
        self.hit(56, 19, 14, 2, Act::Teach(TeachBtn::Ok));

        if t.teach {
            let last = t.points.last().copied().unwrap_or((0, 0));
            label(s, 28, 16, "N:");
            label(s, 32, 16, &format!("{:04}", t.points.len()));
            label(s, 28, 17, "T:");
            field(s, 32, 17, 2, &format!("{:02}", t.tool), false);
            label(s, 28, 18, "X:");
            field(s, 32, 18, 5, &format!("{:05}", last.0.abs()), false);
            label(s, 28, 19, "Y:");
            field(s, 32, 19, 5, &format!("{:05}", last.1.abs()), false);
            for (y, text, b) in [
                (15, CText::BPlusPos, TeachBtn::PlusPos),
                (17, CText::BMinusPos, TeachBtn::MinusPos),
                (19, CText::BMod, TeachBtn::Mod),
            ] {
                button(s, 43, y, 7, self.t(text), false, true);
                self.hit(43, y, 8, 2, Act::Teach(b));
            }
        }
    }
}

#[cfg(test)]
mod reach_tests {
    use super::*;

    fn dlg(reach: (f64, f64)) -> TeachDlg {
        TeachDlg {
            x: 0,
            y: 0,
            z: 0,
            step: 0,
            teach: false,
            origin: (0, 0),
            points: Vec::new(),
            tool: 1,
            max_z: 37.3,
            reach,
            stopped: false,
        }
    }

    #[test]
    fn the_jog_never_leaves_the_table() {
        let mut d = dlg((25.4, 12.7)); // 1000 x 500 mil
        d.jog(-50, -50, 0);
        assert_eq!((d.x, d.y), (0, 0));
        d.jog(5000, 5000, 0);
        assert_eq!((d.x, d.y), (1000, 500));
        d.jog(-100, -100, 0);
        assert_eq!((d.x, d.y), (900, 400));
    }
}
