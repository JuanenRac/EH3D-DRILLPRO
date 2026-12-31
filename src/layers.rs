// =============================================================================
// EH3D-DRILLPRO - src/layers.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The question of which drill layer to open, when the job of a project or a ZIP archive holds more than one: none is taken by itself, because the holes of the
//! others would be left undrilled without anybody having said so.

use std::path::PathBuf;

use crate::app::Input;
use crate::i18n::{str_width, Lang};
use crate::screen::{Screen, BLACK, COLS, CYAN, LIGHT_GRAY, ROWS, WHITE};
use crate::texts::{tr, Text};

/// The most layers shown at once; a longer list scrolls with the selection.
const SHOWN: usize = 12;
const WIDTH: usize = 72;
const LEFT: usize = (COLS - WIDTH) / 2;
const TOP: usize = 3;

/// Where the layers that are asked about come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Source {
    /// The job of an `.eh3d` project.
    Project(PathBuf),
    /// A ZIP archive with several drill files.
    Archive(PathBuf),
}

/// What a key or a click did to the question.
pub(crate) enum Answer {
    Waiting,
    /// The layer (its path inside the job or the archive) that was chosen.
    Chosen(String),
    Cancelled,
}

/// The window that is open while the person chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LayerChoice {
    pub(crate) source: Source,
    /// Each layer: its path, and what is shown for it.
    layers: Vec<(String, String)>,
    sel: usize,
}

impl LayerChoice {
    pub(crate) fn new(source: Source, layers: Vec<(String, String)>) -> LayerChoice {
        LayerChoice {
            source,
            layers,
            sel: 0,
        }
    }

    fn first(&self) -> usize {
        (self.sel + 1).saturating_sub(SHOWN)
    }

    pub(crate) fn input(&mut self, input: Input) -> Answer {
        let last = self.layers.len().saturating_sub(1);
        match input {
            Input::Up | Input::BackTab => self.sel = self.sel.saturating_sub(1),
            Input::Down | Input::Tab => self.sel = (self.sel + 1).min(last),
            Input::PageUp => self.sel = self.sel.saturating_sub(SHOWN),
            Input::PageDown => self.sel = (self.sel + SHOWN).min(last),
            Input::Enter => {
                return self
                    .layers
                    .get(self.sel)
                    .map_or(Answer::Cancelled, |l| Answer::Chosen(l.0.clone()))
            }
            Input::Esc => return Answer::Cancelled,
            _ => {}
        }
        Answer::Waiting
    }

    /// A click on a layer chooses it.
    pub(crate) fn click(&mut self, col: usize, row: usize) -> Answer {
        let first = self.first();
        let rows = self.layers.len().min(SHOWN);
        if (LEFT + 1..LEFT + WIDTH - 1).contains(&col) && (TOP + 2..TOP + 2 + rows).contains(&row) {
            self.sel = first + row - (TOP + 2);
            return self.input(Input::Enter);
        }
        Answer::Waiting
    }

    pub(crate) fn render(&self, s: &mut Screen, lang: Lang) {
        let rows = self.layers.len().min(SHOWN);
        let height = (rows + 6).min(ROWS - TOP);
        s.window(
            LEFT,
            TOP,
            WIDTH,
            height,
            tr(lang, Text::LayerTitle),
            BLACK,
            CYAN,
        );
        let first = self.first();
        for (row, (i, layer)) in self
            .layers
            .iter()
            .enumerate()
            .skip(first)
            .take(rows)
            .enumerate()
        {
            let (fg, bg) = if i == self.sel {
                (WHITE, BLACK)
            } else {
                (BLACK, LIGHT_GRAY)
            };
            s.fill(LEFT + 2, TOP + 2 + row, WIDTH - 4, 1, ' ', fg, bg);
            let mut shown = String::new();
            for c in layer.1.chars() {
                if str_width(&shown) + crate::i18n::cell_width(c) > WIDTH - 6 {
                    break;
                }
                shown.push(c);
            }
            s.text(LEFT + 3, TOP + 2 + row, &shown, fg, bg);
        }
        s.text(
            LEFT + 2,
            TOP + rows + 3,
            tr(lang, Text::LayerHint),
            BLACK,
            CYAN,
        );
    }
}
