// =============================================================================
// EH3D-DRILLPRO - src/textapp.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What a text-mode front end needs from an application.

use crate::app::Input;
use crate::i18n::Lang;
use crate::screen::Screen;

/// What the field that is being edited allows (for the context menu of the window).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldState {
    /// Part of the text is selected.
    pub selected: bool,
    /// The field has some text.
    pub has_text: bool,
    /// Undo has something to bring back.
    pub can_undo: bool,
}

/// The keys that start or confirm a job: held down, one of them must answer only once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guarded {
    Enter,
    Space,
}

/// How long after a press the same key is taken as still held, where the terminal never says when a key is released.
const HELD_GAP: std::time::Duration = std::time::Duration::from_millis(1100);

/// Keeps a held key from answering again and again. A terminal that reports releases is believed; one that does not (and one that repeats a
/// held key as new presses) is kept waiting a little over the delay with which a keyboard starts to repeat.
#[derive(Debug, Default)]
pub struct KeyGuard {
    releases_seen: bool,
    held: [bool; 2],
    last: [Option<std::time::Instant>; 2],
}

impl KeyGuard {
    /// Whether this press is a new one; `repeat` is what the system says of it, where it says.
    pub fn press(&mut self, key: Guarded, repeat: bool, now: std::time::Instant) -> bool {
        let i = key as usize;
        let fresh = !repeat
            && if self.releases_seen {
                !self.held[i]
            } else {
                self.last[i].is_none_or(|t| now.saturating_duration_since(t) >= HELD_GAP)
            };
        self.held[i] = true;
        self.last[i] = Some(now);
        fresh
    }

    pub fn release(&mut self, key: Guarded) {
        self.releases_seen = true;
        self.held[key as usize] = false;
    }
}

pub trait TextApp {
    fn handle(&mut self, input: Input);
    fn click(&mut self, col: usize, row: usize);
    /// Advances background work by one step; returns true while more work remains.
    fn tick(&mut self) -> bool;
    fn render(&self, screen: &mut Screen);
    /// The mouse wheel: positive lines scroll down, negative up. Nothing happens where there is nothing to scroll.
    fn scroll(&mut self, _lines: isize) {}
    fn lang(&self) -> Lang;
    fn wants_quit(&self) -> bool;
    /// Takes back a quit the application asked for, because something must be said first. `false` when the application cannot take it back.
    fn keep_open(&mut self) -> bool {
        false
    }
    /// Keeps the work in the `.eh3d` project it was opened from (Ctrl+S). Nothing happens without one.
    fn save_project(&mut self) {}
    /// The field being edited, when there is one.
    fn field_state(&self) -> Option<FieldState> {
        None
    }
    /// The selected text of the field being edited.
    fn field_copy(&self) -> Option<String> {
        None
    }
    /// Takes the selected text out of the field being edited.
    fn field_cut(&mut self) -> Option<String> {
        None
    }
    /// Puts text in the field being edited, in place of the selection.
    fn field_paste(&mut self, _text: &str) {}
    fn field_select_all(&mut self) {}
    fn field_undo(&mut self) {}
    /// Whether the window fills the screen (`None` where the application has no such setting).
    fn fullscreen(&self) -> Option<bool> {
        None
    }
    fn set_fullscreen(&mut self, _on: bool) {}
}

/// Holds the program open while a stop is still on its way to the server (see [`crate::runner::stops_undelivered`]): closing would end the thread that
/// delivers it. The person is told, and asking a second time leaves anyway.
#[derive(Debug, Default)]
pub struct CloseGate {
    warned: bool,
    /// A quit the application could not take back: it waits for the stop, and is not a second asking.
    parked: bool,
}

impl CloseGate {
    /// The window's close button or Ctrl+C: whether to leave now.
    pub fn close(&mut self, undelivered: usize) -> bool {
        if undelivered == 0 || self.warned {
            return true;
        }
        self.warned = true;
        false
    }

    /// The application asks to quit (its own menu): whether to leave now.
    pub fn quit<A: TextApp + ?Sized>(&mut self, app: &mut A, undelivered: usize) -> bool {
        if undelivered == 0 {
            return true;
        }
        if self.parked {
            return false;
        }
        if self.warned {
            return true;
        }
        self.warned = true;
        self.parked = !app.keep_open();
        false
    }

    /// Draws the warning while a close is held.
    pub fn show(&mut self, screen: &mut Screen, lang: Lang, undelivered: usize) {
        if undelivered == 0 {
            *self = Self::default();
        }
        if self.warned {
            let line = crate::texts::tr(lang, crate::texts::Text::StopNotDelivered);
            let n = crate::i18n::str_width(line);
            crate::classic::ui::alert_strip(
                screen,
                40usize.saturating_sub(n / 2 + 1),
                2,
                n + 2,
                line,
            );
        }
    }
}
