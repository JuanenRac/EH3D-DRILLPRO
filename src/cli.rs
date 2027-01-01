// =============================================================================
// EH3D-DRILLPRO - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The command line shared by the programs and their front ends (window and console).

use std::path::PathBuf;

use crate::i18n::Lang;

/// File where the chosen language is remembered between runs.
pub fn settings_path(name: &str) -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(name)
}

/// What is remembered between runs in the settings file: the language (the first line, its code) and the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Prefs {
    pub lang: Option<Lang>,
    /// The window fills the screen (a line `fullscreen=1`); off is the window maximized.
    pub fullscreen: bool,
}

/// Reads the settings file. A file with only a language code (the older form) is read as the window not full-screen.
pub fn parse_prefs(text: &str) -> Prefs {
    let mut lines = text.lines();
    let lang = lines.next().and_then(Lang::from_code);
    let fullscreen = lines.any(|l| {
        l.split_once('=')
            .is_some_and(|(k, v)| k.trim() == "fullscreen" && matches!(v.trim(), "1" | "true"))
    });
    Prefs { lang, fullscreen }
}

/// The text of the settings file.
pub fn render_prefs(lang: Lang, fullscreen: bool) -> String {
    if fullscreen {
        format!(
            "{}
fullscreen=1
",
            lang.code()
        )
    } else {
        lang.code().to_string()
    }
}

/// Reads what the settings file `settings` remembers.
pub fn load_prefs(settings: &str) -> Prefs {
    std::fs::read_to_string(settings_path(settings))
        .map(|t| parse_prefs(&t))
        .unwrap_or_default()
}

/// Remembers the language and the window.
pub fn save_prefs(settings: &str, lang: Lang, fullscreen: bool) {
    let _ = std::fs::write(settings_path(settings), render_prefs(lang, fullscreen));
}

/// What the command line asks for.
#[derive(Debug, Clone)]
pub struct Options {
    pub lang: Lang,
    /// The folder of the configuration and the tool table.
    pub data: PathBuf,
    pub file: Option<PathBuf>,
    /// The drill layer of the job of a project or of an archive (`--layer NAME`), so that it is not asked.
    pub layer: Option<String>,
    /// The machine file to use instead of the default one.
    pub connection: Option<PathBuf>,
    /// The menu-driven interface instead of the classic screens.
    pub modern: bool,
    /// Print the screen as text and leave.
    pub dump: bool,
    /// Keys to play before a screenshot (`--keys alt+v,enter`), the file of the screenshot and the frames to wait.
    pub keys: String,
    /// A pointer for the pictures (`--point COLUMN,ROW` or `--point COLUMN,ROW,down`): where it rests on the screen and whether it is pressed.
    pub point: Option<(usize, usize, bool)>,
    pub shot: Option<PathBuf>,
    pub wait: u32,
    /// Lists the machines and the stations of the server and leaves (`--machines`).
    pub machines: bool,
    /// The machine of the server the jobs are for, instead of the one in the machine file (`--machine ID`).
    pub machine: Option<String>,
    /// Asks the server how it is and prints the metrics of the link, then leaves (`--server-status`).
    pub server_status: bool,
}

/// What the arguments ask for, before anything is done with them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    /// Every argument is known: the program runs.
    Run,
    /// `--help` or `-h` is among them.
    Help,
    /// The command line is used wrongly, with the reason.
    Wrong(String),
}

/// Looks at the arguments that [`parse_from`] reads and says whether one of them is unknown, lacks its value or has a value that cannot be used.
pub fn check_args(args: &[String]) -> Check {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return Check::Help;
    }
    let mut args = args.iter();
    let mut file = false;
    let mut layer = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--dump" | "--machines" | "--server-status" | "--modern" | "--classic" => {}
            "--lang" | "--data" | "--drill-format" | "--connection" | "--machine" | "--keys"
            | "--shot" | "--point" | "--wait" | "--layer" => {
                layer |= a == "--layer";
                let Some(v) = args.next().filter(|v| !v.starts_with("--")) else {
                    return Check::Wrong(format!("{a} needs a value"));
                };
                let usable = match a.as_str() {
                    "--lang" => Lang::from_code(v).is_some(),
                    "--drill-format" => crate::drill_format::NumberFormat::from_setting(v).is_ok(),
                    "--wait" => v.parse::<u32>().is_ok(),
                    "--point" => {
                        v.split(',')
                            .take(2)
                            .filter(|n| n.trim().parse::<usize>().is_ok())
                            .count()
                            == 2
                    }
                    _ => true,
                };
                if !usable {
                    return Check::Wrong(format!("{a}: '{v}' cannot be used"));
                }
            }
            other if other.len() > 1 && other.starts_with('-') => {
                return Check::Wrong(format!("{other}: unknown option"));
            }
            other if file => return Check::Wrong(format!("{other}: only one file can be given")),
            _ => file = true,
        }
    }
    if layer && !file {
        return Check::Wrong("--layer needs a file".into());
    }
    Check::Run
}

/// The first option of `args` that only a program with a window can do (a picture of it and what is played for it).
pub fn window_option(args: &[String]) -> Option<&str> {
    args.iter()
        .map(String::as_str)
        .find(|a| matches!(*a, "--shot" | "--keys" | "--point" | "--wait"))
}

/// Answers `--help` with `usage` and ends with 0, and ends with 2 after saying what is wrong with the command line; otherwise returns.
pub fn guard(usage: &str) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match check_args(&args) {
        Check::Run => {}
        Check::Help => {
            println!("{usage}");
            std::process::exit(0);
        }
        Check::Wrong(why) => {
            eprintln!("error: {why}\n{usage}");
            std::process::exit(2);
        }
    }
}

/// Reads the arguments. `settings` names the file that remembers the language; `data_file` is the configuration file
/// that tells which folder holds the program's files when `--data` is not given.
pub fn parse(settings: &str, data_file: &str) -> Options {
    parse_from(std::env::args().skip(1), settings, data_file)
}

/// [`parse`] over any list of arguments.
pub fn parse_from(
    args: impl IntoIterator<Item = String>,
    settings: &str,
    data_file: &str,
) -> Options {
    let mut o = Options {
        lang: load_prefs(settings).lang.unwrap_or_default(),
        data: crate::config::find_data_dir(data_file),
        file: None,
        layer: None,
        connection: None,
        modern: false,
        dump: false,
        keys: String::new(),
        point: None,
        shot: None,
        wait: 8,
        machines: false,
        machine: None,
        server_status: false,
    };
    let mut args = args.into_iter();
    let mut drill_format = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--lang" => {
                if let Some(l) = args.next().and_then(|c| Lang::from_code(&c)) {
                    o.lang = l;
                }
            }
            "--data" => {
                if let Some(d) = args.next() {
                    o.data = PathBuf::from(d);
                }
            }
            "--drill-format" => drill_format = Some(args.next().unwrap_or_default()),
            "--layer" => o.layer = args.next(),
            "--connection" => o.connection = args.next().map(PathBuf::from),
            "--dump" => o.dump = true,
            "--machines" => o.machines = true,
            "--machine" => o.machine = args.next(),
            "--server-status" => o.server_status = true,
            "--modern" => o.modern = true,
            "--classic" => o.modern = false,
            "--keys" => o.keys = args.next().unwrap_or_default(),
            "--shot" => o.shot = args.next().map(PathBuf::from),
            "--point" => {
                let v = args.next().unwrap_or_default();
                let mut it = v.split(',');
                let c = it.next().and_then(|s| s.trim().parse().ok());
                let r = it.next().and_then(|s| s.trim().parse().ok());
                if let (Some(c), Some(r)) = (c, r) {
                    o.point = Some((c, r, it.next().is_some_and(|s| s.trim() == "down")));
                }
            }
            "--wait" => {
                if let Some(n) = args.next().and_then(|n| n.parse().ok()) {
                    o.wait = n;
                }
            }
            other => o.file = Some(PathBuf::from(other)),
        }
    }
    if let Some(name) = drill_format {
        match crate::drill_format::NumberFormat::from_setting(&name) {
            Ok(chosen) => {
                if let Err(e) = crate::drill_format::save(&o.data, chosen) {
                    eprintln!("{}: {e}", crate::drill_format::FILE);
                }
            }
            Err(wrong) => eprintln!(
                "--drill-format '{wrong}': {}",
                crate::drill_format::how_to_choose(o.lang.code())
            ),
        }
    }
    o
}

/// The classic screens over `engine`, with the machine link and the file the command line names.
pub fn start_classic<E: crate::classic::engine::ClassicEngine>(
    mut engine: E,
    o: &Options,
) -> crate::classic::ClassicApp<E> {
    match crate::protocol::connection::load(o.connection.as_deref()) {
        Ok(mut c) => {
            if let Some(m) = &o.machine {
                c.server_machine = m.clone();
            }
            engine.set_connection(c)
        }
        Err(e) => engine.set_error(e),
    }
    let mut app = crate::classic::ClassicApp::with_engine(engine);
    app.set_machine_file(o.connection.clone());
    if let Some(name) = &o.layer {
        app.engine.want_layer(name);
    }
    if let Some(f) = &o.file {
        if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) {
            app.load_zip(f);
        } else {
            app.load_file(f);
        }
    }
    app
}

/// The screen of `app` as plain text (the `--dump` option).
pub fn dump_text(app: &impl crate::textapp::TextApp) -> String {
    let mut s = crate::screen::Screen::default();
    app.render(&mut s);
    s.to_text()
}

/// `--machines`: asks the server for the whole fleet and prints it (the stations with their machines, what each is doing and its job).
/// Returns the code the program leaves with: 0 when the server answered, 1 when the machine file cannot be read or the server did not answer, 2 when the option makes no sense for the machine file (its connection is not `server`).
pub fn print_fleet(o: &Options) -> i32 {
    let config = match crate::protocol::connection::load(o.connection.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    if config.kind != crate::protocol::connection::Kind::Server {
        eprintln!("the connection of the machine file is not `server`: there is no fleet to list");
        return 2;
    }
    match crate::server_link::Client::new(&config).fleet() {
        Ok(f) => {
            let s = f.summary();
            print!("{}", f.to_text());
            println!(
                "{} machines: {} free, {} busy, {} waiting for the operator; {} stations",
                s.machines, s.idle, s.busy, s.waiting, s.stations
            );
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

/// `--server-status`: asks the server how it is (`/health`) and prints it with the metrics of the requests of the link. Returns the code the program leaves with: 0 when the server answered, 1 when the machine file cannot be read or the server did not answer, 2 when the machine file has no `server_address` (the option makes no sense for it).
pub fn print_server_status(o: &Options) -> i32 {
    let config = match crate::protocol::connection::load(o.connection.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    if config.server_address.is_empty() {
        eprintln!("the machine file has no server_address: there is no server to ask");
        return 2;
    }
    match crate::server_link::Client::new(&config).status() {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

#[cfg(test)]
mod prefs_tests {
    use super::*;

    #[test]
    fn the_older_file_with_only_the_language_is_still_read() {
        let p = parse_prefs("de");
        assert_eq!(p.lang, Some(Lang::De));
        assert!(!p.fullscreen);
    }

    #[test]
    fn a_new_file_has_no_full_screen_by_default() {
        assert_eq!(parse_prefs(""), Prefs::default());
        assert!(
            !parse_prefs(
                "es
"
            )
            .fullscreen
        );
    }

    #[test]
    fn the_window_setting_comes_back() {
        let text = render_prefs(Lang::Fr, true);
        assert_eq!(
            parse_prefs(&text),
            Prefs {
                lang: Some(Lang::Fr),
                fullscreen: true
            }
        );
        assert_eq!(
            parse_prefs(&render_prefs(Lang::Fr, false)),
            Prefs {
                lang: Some(Lang::Fr),
                fullscreen: false
            }
        );
    }

    #[test]
    fn a_line_that_is_not_the_setting_is_ignored() {
        assert!(
            !parse_prefs(
                "en
fullscreen=0
other=1
"
            )
            .fullscreen
        );
        assert!(
            parse_prefs(
                "en
other=1
fullscreen = 1"
            )
            .fullscreen
        );
    }
}

#[cfg(test)]
mod window_option_tests {
    use super::window_option;

    #[test]
    fn a_picture_option_is_named_for_the_program_without_a_window() {
        let args = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(
            window_option(&args(&["a.ncd", "--shot", "a.png"])),
            Some("--shot")
        );
        assert_eq!(window_option(&args(&["--modern", "--machine", "b1"])), None);
    }
}
