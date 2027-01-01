// =============================================================================
// EH3D-DRILLPRO - src/bin/drillpro_console.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! DRILLPRO front end (console): the same screens in a terminal, with the keyboard and the mouse; no window system needed.
//!
//! Usage: `drillpro-console [FILE.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--connection FILE] [--drill-format NAME] [--layer NAME] [--modern] [--dump]`
//!
//! The terminal must be at least 80 columns by 25 rows. `Ctrl+C` leaves at once.

use eh3d_drillpro::app::App;
use eh3d_drillpro::cli;
use eh3d_drillpro::console;

const SETTINGS: &str = "eh3d-drillpro.lang";
const USAGE: &str = "\
usage: drillpro-console [FILE.NCD] [options]
\x20 --layer NAME         the drill layer of a project or archive with several, without asking
\x20 --lang CODE          en, es, it, de, fr, pt, zh or ja
\x20 --data DIR           the folder of the configuration and the tool table
\x20 --connection FILE    another machine file
\x20 --drill-format NAME  how the numbers of a drill file are written (kept in the data folder)
\x20 --modern, --classic  the menu-driven interface, or the classic screens (the default)
\x20 --dump               print the screen as text and leave
\x20 -h, --help           this help";

fn main() -> std::io::Result<()> {
    eh3d_drillpro::crash::install("drillpro-console", env!("CARGO_PKG_VERSION"));
    cli::guard(USAGE);
    let o = cli::parse(SETTINGS, "DRILLPRO.DCF");
    if o.modern {
        let mut app = App::new(o.lang, &o.data);
        match eh3d_drillpro::protocol::connection::load(o.connection.as_deref()) {
            Ok(c) => app.set_connection(c),
            Err(e) => app.set_error(e),
        }
        if let Some(name) = &o.layer {
            app.set_layer(name);
        }
        if let Some(f) = &o.file {
            app.load_file(f);
            app.offer_drill_format(f);
        }
        if o.dump {
            let mut s = eh3d_drillpro::screen::Screen::default();
            app.render(&mut s);
            print!("{}", s.to_text());
            return Ok(());
        }
        return console::run(app, SETTINGS);
    }
    let app = cli::start_classic(App::new(o.lang, &o.data), &o);
    if o.dump {
        print!("{}", cli::dump_text(&app));
        return Ok(());
    }
    console::run(app, SETTINGS)
}
