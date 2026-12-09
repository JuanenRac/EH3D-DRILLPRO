// =============================================================================
// EH3D-DRILLPRO - src/classic/ui.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Widgets of the classic (MS-DOS style) look, drawn on the 80x25 [`Screen`].
//!
//! The proportions and colours follow the original programs: a grey desktop with a blue dither, grey
//! windows with a white double frame and a drop shadow, blue input fields, green buttons with a yellow
//! hot letter, cyan lists. Everything is drawn with the cells of [`Screen`], so tests can read it back.

use crate::i18n::{cell_width, str_width};
use crate::screen::*;

thread_local! {
    /// Whether the cursor of a field being edited is drawn in the frame that is being built: the window turns it on and off so that it blinks. It is on
    /// until someone says otherwise (the tests read the cursor back).
    static CURSOR_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// How long the cursor stays on and then off, in milliseconds.
pub const BLINK_MS: u128 = 530;

/// The phase of the blinking cursor after `elapsed_ms` of the program: on for the first half of each period and off for the second.
pub fn cursor_phase(elapsed_ms: u128) -> bool {
    (elapsed_ms / BLINK_MS) & 1 == 0
}

/// Sets whether the cursor is drawn in the frame that is going to be built (by the thread that builds it).
pub fn set_cursor_on(on: bool) {
    CURSOR_ON.with(|c| c.set(on));
}

/// Whether the cursor is drawn in the frame that is being built.
pub fn cursor_on() -> bool {
    CURSOR_ON.with(|c| c.get())
}

/// Window and desktop grey.
pub const GREY: u8 = LIGHT_GRAY;
/// Text of labels.
pub const INK: u8 = BLACK;
/// Hot letters and highlighted list entries.
pub const HOT: u8 = YELLOW;
/// Label of the focused control.
pub const FOCUS: u8 = WHITE;
/// Disabled button text.
pub const DISABLED: u8 = DARK_GRAY;

/// The desktop: a blue dither on 23 rows and a plain grey strip under it.
pub fn desktop(s: &mut Screen) {
    s.fill(0, 0, COLS, ROWS - 2, '\u{2591}', BLUE, GREY);
    s.fill(0, ROWS - 2, COLS, 2, ' ', GREY, GREY);
}

/// Grey window with a white double frame and, when `title_on_frame`, the title written into the top line.
/// The drop shadow is two cells wide on the right and one row high below.
pub fn window(
    s: &mut Screen,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    title: &str,
    title_on_frame: bool,
) {
    s.fill(x, y, w, h, ' ', GREY, GREY);
    s.frame(x, y, w, h, WHITE, GREY);
    if title_on_frame && !title.is_empty() {
        let t = format!(" {title} ");
        s.text_centered(y, x, w, &t, WHITE, GREY);
    }
    s.shadow(x, y, w, h);
    // the grey strip under the desktop is never shadowed
    s.fill(0, ROWS - 2, COLS, 2, ' ', GREY, GREY);
}

/// A label in the window ink.
pub fn label(s: &mut Screen, x: usize, y: usize, text: &str) -> usize {
    s.hot_text(x, y, text, INK, HOT, GREY)
}

/// A label whose first marked letter is the hot key; `focused` turns the body white.
pub fn caption(s: &mut Screen, x: usize, y: usize, text: &str, focused: bool) -> usize {
    s.hot_text(x, y, text, if focused { FOCUS } else { INK }, HOT, GREY)
}

/// Input field: one blue cell of margin on each side of the text; `width` is the text width.
/// While editing the field turns green and shows a cursor in the first cell.
pub fn field(s: &mut Screen, x: usize, y: usize, width: usize, text: &str, editing: bool) {
    let bg = if editing { GREEN } else { BLUE };
    let fg = if editing { BLACK } else { WHITE };
    s.fill(x, y, width + 2, 1, ' ', bg, bg);
    let shown: String = text.chars().take(width).collect();
    s.text(x + 1, y, &shown, fg, bg);
}

/// Right-aligned field text (numbers).
pub fn number_field(s: &mut Screen, x: usize, y: usize, width: usize, text: &str, editing: bool) {
    let n = str_width(text);
    let pad = width.saturating_sub(n);
    field(
        s,
        x,
        y,
        width,
        &format!("{}{text}", " ".repeat(pad)),
        editing,
    );
}

/// Green button of `width` cells with its drop shadow (one cell right, one row below).
/// `label` marks the hot letter with `~`. A disabled button shows only grey text.
pub fn button(
    s: &mut Screen,
    x: usize,
    y: usize,
    width: usize,
    label: &str,
    focused: bool,
    enabled: bool,
) {
    let plain: String = label.chars().filter(|&c| c != '~').collect();
    let n = str_width(&plain);
    let left = width.saturating_sub(n) / 2;
    if enabled {
        s.fill(x, y, width, 1, ' ', GREEN, GREEN);
        s.hot_text(
            x + left,
            y,
            label,
            if focused { FOCUS } else { INK },
            HOT,
            GREEN,
        );
    } else {
        s.text(x + left, y, &plain, DISABLED, GREY);
    }
    // right and bottom shadow: half cells, as the original draws them
    s.put(x + width, y, '\u{2580}', GREY, BLACK);
    for xx in x + 1..x + width + 1 {
        s.put(xx, y + 1, '\u{2580}', BLACK, GREY);
    }
}

/// A group of radio buttons on a cyan box; `rows` are the already translated labels. The group that has the
/// keyboard focus writes its selected entry in white.
pub fn radio_group(
    s: &mut Screen,
    x: usize,
    y: usize,
    w: usize,
    rows: &[String],
    selected: usize,
    focused: bool,
) {
    s.fill(x, y, w, rows.len(), ' ', CYAN, CYAN);
    for (i, r) in rows.iter().enumerate() {
        let mark = if i == selected { "(\u{2022})" } else { "( )" };
        let ink = if focused && i == selected {
            WHITE
        } else {
            BLACK
        };
        s.text(x + 1, y + i, mark, ink, CYAN);
        s.text(x + 5, y + i, r, ink, CYAN);
    }
}

/// A field being edited: green with black text and the cursor drawn as an inverted cell (a bar in the first cell while
/// the text is still selected).
pub fn edit_field(
    s: &mut Screen,
    x: usize,
    y: usize,
    width: usize,
    e: &crate::classic::edit::LineEdit,
) {
    field(s, x, y, width, &e.text, true);
    if !cursor_on() {
        return;
    }
    if e.fresh {
        s.put(x + 1, y, '\u{2595}', GREEN, BLACK);
    } else {
        let ch = e.text.chars().nth(e.cursor).unwrap_or(' ');
        let at = x + 1 + e.cursor.min(width.saturating_sub(1));
        s.put(at, y, ch, GREEN, BLACK);
    }
}

/// Dark-red strip with yellow text ("Press ESC to stop").
pub fn alert_strip(s: &mut Screen, x: usize, y: usize, w: usize, text: &str) {
    s.fill(x, y, w, 1, ' ', YELLOW, RED);
    s.text_centered(y, x, w, text, YELLOW, RED);
}

/// Width of a string in cells (re-exported for the dialogs).
pub fn width(text: &str) -> usize {
    text.chars().map(cell_width).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classic::edit::{Kind, LineEdit};

    #[test]
    fn the_cursor_of_a_field_blinks() {
        // the phase: on for half a second, off for half a second, and so on
        assert!(cursor_phase(0));
        assert!(cursor_phase(BLINK_MS - 1));
        assert!(!cursor_phase(BLINK_MS));
        assert!(!cursor_phase(2 * BLINK_MS - 1));
        assert!(cursor_phase(2 * BLINK_MS));
        // an edited field shows the cursor cell while it is on and the plain field while it is off
        let mut e = LineEdit::new("12.5", Kind::Number, 8);
        e.fresh = false;
        e.cursor = 1;
        let mut on = Screen::default();
        set_cursor_on(true);
        edit_field(&mut on, 5, 3, 8, &e);
        let mut off = Screen::default();
        set_cursor_on(false);
        edit_field(&mut off, 5, 3, 8, &e);
        set_cursor_on(true);
        assert_ne!(on.get(7, 3), off.get(7, 3));
        assert_eq!(on.get(6, 3), off.get(6, 3));
        // the first cell of a field whose text is still selected blinks too
        let fresh = LineEdit::new("12.5", Kind::Number, 8);
        let mut a = Screen::default();
        edit_field(&mut a, 5, 3, 8, &fresh);
        let mut b = Screen::default();
        set_cursor_on(false);
        edit_field(&mut b, 5, 3, 8, &fresh);
        set_cursor_on(true);
        assert_ne!(a.get(6, 3), b.get(6, 3));
    }
}
