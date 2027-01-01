// =============================================================================
// EH3D-DRILLPRO - src/app.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Application state and text-mode rendering, independent of any windowing toolkit.

use std::path::{Path, PathBuf};

use crate::config::{self, Config};
use crate::drill_format::NumberFormat;
use crate::eh3dfile::{self, Changed, Choice, ProjectJob};
use crate::i18n::{str_width, Lang};
use crate::job::{bounds_mm, sort_holes, travel_mm, Geometry, Sorting};
use crate::layers::{Answer, LayerChoice, Source};
use crate::ncd::{self, DrillFile};
use crate::progress::Progress;
use crate::protocol::connection::{ConnectionConfig, Kind as ConnectionKind};
use crate::protocol::job::{plan_drill_job_marked, Item, JobHole, JobMachine, JobTool, Pause};
use crate::protocol::{connect, Simulator};
use crate::runner::{RealRun, RunState};
use crate::screen::*;
use crate::textapp::TextApp;
use crate::texts::{tr, Text};
use crate::tools::{self, Tool};
use eh3d_bungard_formats::error::Code;
use eh3d_bungard_formats::limits::ReaderLimits;
use eh3d_project::manufacturing::JobFile;
use eh3d_project::suitetext::S;
use eh3d_project::suiteview;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Char(char),
    Alt(char),
    Enter,
    Esc,
    Up,
    Down,
    PageUp,
    PageDown,
    Tab,
    BackTab,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Mode {
    Main,
    FileDialog,
    Vectors,
    Tools,
    Config,
    Sort,
    Language,
    Running,
    ConfirmQuit,
    /// The window that asks for the number format of the drill files that declare none.
    Format,
    /// The summary of the job (what it does, how long, how far the axes go, what looks wrong) waits for Enter before a machine that moves is started.
    ConfirmStart,
}

pub(crate) struct Loaded {
    pub(crate) path: PathBuf,
    pub(crate) file: DrillFile,
    /// The size and hash of the bytes it was read from, for the record of a job.
    pub(crate) content: String,
}

pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) dir: bool,
}

pub(crate) struct Run {
    pub(crate) items: Vec<Item>,
    pub(crate) next: usize,
    pub(crate) total_holes: usize,
    /// Holes whose stroke has been completed.
    pub(crate) done: usize,
    pub(crate) sim: Simulator,
    pub(crate) connected: bool,
    /// The job on a real machine (a connection other than `demo`); the simulator above is then unused.
    pub(crate) real: Option<RealRun>,
    /// The time each item takes and the item that finishes each hole: the holes done and the time left come from the item the job has reached.
    pub(crate) progress: Progress,
    /// The holes of the job in the order they are drilled (with the copies of a panel).
    pub(crate) plan: Vec<JobHole>,
    /// Holes left out because they fall outside the working area.
    pub(crate) skipped: usize,
    /// The simulated job waits for the operator at this dialog.
    pub(crate) waiting: Option<Pause>,
    /// Seconds of machine time already spent on the item that is running (the simulated job follows the clock).
    pub(crate) item_clock: f64,
    /// The sound of the tool change has been played for the dialog that is on.
    pub(crate) pause_sounded: bool,
    /// The items after which the head is clear of the board (the end of each hole): where a pause can hold.
    pub(crate) safe: Vec<usize>,
    /// The pause of the simulated job (a real run keeps its own).
    pub(crate) hold: crate::hold::SimHold,
}

impl Run {
    /// How much of the job is done (0 to 1, by the time the items take on the machine) and the seconds left.
    pub(crate) fn time_progress(&self) -> (f64, f64) {
        // a real run is at the item the machine reports; the simulated one is also part-way into the item it is on
        let into = if self.real.is_some() {
            0.0
        } else {
            self.item_clock
        };
        (
            self.progress.fraction(self.next, into),
            self.progress.remaining_seconds(self.next, into),
        )
    }
}

pub struct App {
    /// The layer of a project that is loaded, when the job came from an `.eh3d` file.
    project: Option<ProjectJob>,
    pub lang: Lang,
    /// The machine moved by hand while the Offset Teach window is open (a real connection only).
    pub(crate) teach: Option<crate::runner::TeachSession>,
    /// The link the next hand session uses instead of the one of the connection (a simulator that is watched).
    pub(crate) teach_link: Option<Box<dyn crate::protocol::Transport + Send>>,
    pub(crate) mode: Mode,
    pub(crate) dir: PathBuf,
    pub(crate) entries: Vec<Entry>,
    pub(crate) sel: usize,
    pub(crate) loaded: Option<Loaded>,
    pub(crate) error: Option<String>,
    /// What the last start found that the person should know but that does not stop the job (tools that run with the cautious defaults).
    pub(crate) warning: Option<String>,
    pub(crate) tools: Vec<Tool>,
    pub(crate) tools_found: bool,
    pub(crate) config: Option<Config>,
    pub(crate) settings: Option<crate::config::MachineSettings>,
    pub(crate) sorting: Sorting,
    pub(crate) geometry: Geometry,
    pub(crate) run: Option<Run>,
    pub(crate) board_mm: f64,
    pub(crate) connection: ConnectionConfig,
    /// The folder of `DRILLPRO.DTD` and `DRILLPRO.DCF`, and the text of both files as they were read (to write them back).
    pub(crate) data_dir: PathBuf,
    /// How a drill file that does not declare its number format is read; `None` refuses it.
    drill_format: Option<NumberFormat>,
    /// The last file asked for was refused because it does not declare its number format and the chosen one (or none) cannot read it.
    format_refused: bool,
    /// The file the format window of the menu screens reads again once a format is chosen.
    format_path: Option<PathBuf>,
    pub(crate) config_text: Option<String>,
    pub(crate) tools_text: Option<String>,
    /// What the main form and the Panelization dialog add to the job.
    pub(crate) job_options: crate::job::JobOptions,
    /// The lines of the summary that wait for the person's answer, and whether it was accepted (the next start goes through).
    pub(crate) summary: Option<Vec<String>>,
    pub(crate) summary_ok: bool,
    pub quit: bool,
    /// What a person is being asked to agree to before the plan is written into the project; `None` while nothing is asked.
    asking: Option<Vec<String>>,
    /// The window of a project that another program saved since it was read; `None` while there is nothing to say.
    changed: Option<Changed>,
    /// The machine file is the one that comes inside the program (the data folder has none): a machine that moves is not run with it.
    pub(crate) config_builtin: bool,
    /// A file could not be read while another one stays loaded: the next start says so instead of running the old one.
    stale: bool,
    /// The question of which drill layer to open, while it is asked.
    choice: Option<LayerChoice>,
    /// The layer the next load takes without asking: the one of the command line (no file) or the one already chosen for a file that is read again.
    wanted: Option<(Option<PathBuf>, String)>,
    /// The file a choice has just opened (or tried to), for the screens that have something to do after a load.
    chosen: Option<PathBuf>,
    /// The other drill layers of the job that is loaded: they are not drilled with it.
    others: Vec<String>,
    /// Where the layers taken out of a job archive are written.
    zips: crate::classic::Extracts,
}

const MENU_BG: u8 = LIGHT_GRAY;
/// The tools shown at once by the tool window of the menu screens.
const TOOL_ROWS: usize = 15;
const WIN_BG: u8 = CYAN;

impl App {
    /// `data_dir` is where `DRILLPRO.DTD` and `DRILLPRO.DCF` are looked up.
    pub fn new(lang: Lang, data_dir: &Path) -> Self {
        let read = |name: &str| {
            std::fs::read(data_dir.join(name))
                .ok()
                .map(|b| b.iter().map(|&c| c as char).collect::<String>())
        };
        let tool_text = read("DRILLPRO.DTD");
        // a folder with no machine file starts from the one that comes with the program, so the settings (the tool changer bar among them) can be changed and saved
        let own_config = read("DRILLPRO.DCF");
        let config_builtin = own_config.is_none();
        let config_text = own_config.or_else(|| {
            Some(
                include_bytes!("../config/DRILLPRO.DCF")
                    .iter()
                    .map(|&c| c as char)
                    .collect::<String>(),
            )
        });
        let config = config_text.as_deref().and_then(config::parse);
        // The machine calibration (correction coefficients) comes from the configuration file.
        let settings = config.as_ref().and_then(|c| c.settings());
        let geometry = crate::job::geometry_from(settings.as_ref());
        // The sorting mode and the board thickness of the job also come from the configuration.
        let sorting = settings
            .as_ref()
            .map_or(Sorting::Special, |m| match m.sorting {
                config::SortMode::None => Sorting::None,
                config::SortMode::XFirst => Sorting::XFirst,
                config::SortMode::YFirst => Sorting::YFirst,
                config::SortMode::Special => Sorting::Special,
            });
        let board_mm = settings.as_ref().map_or(1.0, |m| m.board_mm);
        // a number format that is kept and cannot be read is said, not taken for "none chosen" in silence
        let (drill_format, format_problem) = match crate::drill_format::load(data_dir) {
            Ok(chosen) => (chosen, None),
            Err(why) => (None, Some(format!("{}: {why}", crate::drill_format::FILE))),
        };
        let mut app = App {
            zips: crate::classic::Extracts::new(),
            project: None,
            lang,
            mode: Mode::Main,
            dir: data_dir.to_path_buf(),
            entries: Vec::new(),
            sel: 0,
            loaded: None,
            error: format_problem,
            warning: None,
            tools_found: tool_text.is_some(),
            tools: tool_text.as_deref().map(tools::parse).unwrap_or_default(),
            data_dir: data_dir.to_path_buf(),
            drill_format,
            format_refused: false,
            format_path: None,
            config_text,
            tools_text: tool_text,
            job_options: crate::job::JobOptions::default(),
            settings,
            config: config.clone(),
            sorting,
            geometry,
            run: None,
            teach: None,
            teach_link: None,
            board_mm,
            connection: ConnectionConfig::default(),
            summary: None,
            summary_ok: false,
            quit: false,
            asking: None,
            changed: None,
            config_builtin,
            stale: false,
            choice: None,
            wanted: None,
            chosen: None,
            others: Vec::new(),
        };
        app.dir = crate::config::work_dir(data_dir, app.config.as_ref());
        app.refresh_entries();
        app
    }

    /// How a drill file that does not declare its number format is read; `None` refuses it.
    pub fn drill_format(&self) -> Option<NumberFormat> {
        self.drill_format
    }

    /// Changes [`App::drill_format`] for the files loaded from now on; [`crate::drill_format::save`] keeps it.
    pub fn set_drill_format(&mut self, chosen: Option<NumberFormat>) {
        self.drill_format = chosen;
    }

    /// Whether the last file asked for was refused for its number format: a window then offers to choose one. Nothing is chosen by itself.
    pub fn format_refused(&self) -> bool {
        self.format_refused
    }

    /// Takes the format a person chose in a window and keeps it in the data folder. It is in use even when it cannot be kept; the error says why it was not.
    pub fn choose_drill_format(&mut self, chosen: Option<NumberFormat>) -> Result<(), String> {
        self.drill_format = chosen;
        crate::drill_format::save(&self.data_dir, chosen)
            .map_err(|e| format!("{}: {e}", crate::drill_format::FILE))
    }

    /// Opens the format window of the menu screens when the last file was refused for its format, to read `path` again with the choice.
    pub fn offer_drill_format(&mut self, path: &Path) {
        if self.format_refused {
            self.format_path = Some(path.to_path_buf());
            self.sel = 0;
            self.mode = Mode::Format;
        }
    }

    /// The choice made in the format window of the menu screens: no format keeps the file refused.
    fn accept_format(&mut self) {
        let chosen = crate::drill_format::choices(self.drill_format)
            .get(self.sel)
            .copied()
            .flatten();
        self.mode = Mode::Main;
        let kept = self.choose_drill_format(chosen);
        if let (Some(path), Some(_)) = (self.format_path.take(), chosen) {
            self.load_file(&path);
            if self.error.is_none() {
                self.mode = Mode::Vectors;
            }
            self.offer_drill_format(&path);
        }
        if let Err(e) = kept {
            self.error = Some(e);
        }
    }

    /// Loads a drill file, or the first drill layer of the job of an `.eh3d` project. What was loaded stays when the new one cannot be read.
    pub fn load_file(&mut self, path: &Path) {
        self.format_refused = false;
        if eh3d_project::manufacturing::is_project(path) {
            self.load_project(path);
        } else {
            self.load_plain(path);
        }
        // a load that failed leaves the file of before: the next start says so instead of running it
        self.stale = self.error.is_some() && self.loaded.is_some() && !self.format_refused;
    }

    fn load_plain(&mut self, path: &Path) {
        self.warning = None;
        if matches!(self.wanted, Some((None, _))) {
            self.wanted = None;
            self.error = Some(format!(
                "--layer: {} is not a project or an archive with drill layers",
                path.display()
            ));
            return;
        }
        match std::fs::read(path) {
            Ok(bytes) => {
                // a drill file of its own takes the place of the layer of a project
                if self.load_bytes(path, &bytes) {
                    self.project = None;
                    self.others.clear();
                }
            }
            Err(e) => self.error = Some(format!("{}: {e}", tr(self.lang, Text::ErrRead))),
        }
    }

    /// The layer the load of `source` was told to take, when it was.
    fn take_wanted(&mut self, source: &Path) -> Option<String> {
        match self.wanted.take() {
            Some((of, name)) if of.as_deref().is_none_or(|p| p == source) => Some(name),
            _ => None,
        }
    }

    /// Takes `name` (a path inside the job or the archive, or a file name) as the layer of the next load, which then asks nothing.
    pub fn set_layer(&mut self, name: &str) {
        self.wanted = Some((None, name.to_string()));
    }

    /// Whether the screen is asking which drill layer to open.
    pub fn is_choosing_layer(&self) -> bool {
        self.choice.is_some()
    }

    /// The other drill layers of the job that is loaded, which are not drilled with it.
    pub fn other_layers(&self) -> &[String] {
        &self.others
    }

    /// The drill files of a ZIP archive: the one of the command line is loaded, several are asked about. `false` when there is nothing to ask (a single file).
    pub(crate) fn offer_archive_layers(&mut self, archive: &Path, names: &[String]) -> bool {
        let wanted = self.take_wanted(archive);
        if wanted.is_none() && names.len() < 2 {
            return false;
        }
        match wanted {
            Some(name) => {
                let hits: Vec<&String> = names
                    .iter()
                    .filter(|n| **n == name || n.rsplit('/').next() == Some(name.as_str()))
                    .collect();
                match hits.as_slice() {
                    [one] => self.open_archive_layer(archive, names, one),
                    _ => {
                        self.error = Some(format!(
                            "--layer {name}: the archive has {}",
                            names.join(", ")
                        ));
                        self.chosen = Some(archive.to_path_buf());
                    }
                }
            }
            None => {
                self.error = None;
                self.format_refused = false;
                let listed = names.iter().map(|n| (n.clone(), n.clone())).collect();
                self.choice = Some(LayerChoice::new(
                    Source::Archive(archive.to_path_buf()),
                    listed,
                ));
            }
        }
        true
    }

    fn open_archive_layer(&mut self, archive: &Path, names: &[String], name: &str) {
        match self.zips.take(archive, name) {
            Ok(path) => {
                self.load_file(&path);
                if self.error.is_none() {
                    self.others = names.iter().filter(|n| *n != name).cloned().collect();
                    self.say_layers(names, name);
                }
                self.chosen = Some(path);
            }
            Err(why) => {
                self.error = Some(why);
                self.chosen = Some(archive.to_path_buf());
            }
        }
    }

    /// Says which layer of how many is open and which ones are left, before whatever else the load had to say.
    fn say_layers(&mut self, names: &[String], open: &str) {
        let at = names.iter().position(|n| n == open).unwrap_or(0) + 1;
        let file = open.rsplit('/').next().unwrap_or(open);
        let said = tr(self.lang, Text::LayerOpened)
            .replacen("{}", &at.to_string(), 1)
            .replacen("{}", &names.len().to_string(), 1)
            .replacen("{}", file, 1);
        let left = tr(self.lang, Text::LayerOthers).replace("{}", &self.others.join(", "));
        self.warning =
            crate::summary::join_warnings(Some(format!("{said}. {left}")), self.warning.take());
    }

    /// The answer to the question of the layer.
    fn answer_layer(&mut self, answer: Answer) {
        let name = match answer {
            Answer::Waiting => return,
            Answer::Cancelled => {
                self.choice = None;
                // the file of before stays: the next start says so instead of running it unasked
                self.stale = self.loaded.is_some();
                self.mode = Mode::Main;
                return;
            }
            Answer::Chosen(name) => name,
        };
        let Some(choice) = self.choice.take() else {
            return;
        };
        let source = match choice.source {
            Source::Project(path) => {
                self.wanted = Some((Some(path.clone()), name));
                self.load_file(&path);
                self.chosen = Some(path.clone());
                path
            }
            Source::Archive(path) => {
                let names: Vec<String> = eh3d_archive::Archive::open(&path)
                    .map(|a| {
                        a.entries
                            .iter()
                            .filter(|e| e.kind == eh3d_archive::Kind::Drill)
                            .map(|e| e.name.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                self.open_archive_layer(&path, &names, &name);
                self.chosen.clone().unwrap_or(path)
            }
        };
        // the main screen says which layers are left and whether the plan is out of date: no window goes over it
        self.mode = Mode::Main;
        self.offer_drill_format(&source);
    }

    /// The file the last answer to the question of the layer opened, once.
    pub(crate) fn take_chosen(&mut self) -> Option<PathBuf> {
        self.chosen.take()
    }

    fn load_project(&mut self, path: &Path) {
        self.warning = None;
        let wanted = self.take_wanted(path);
        let layers = match eh3dfile::drill_layers(path) {
            Ok(layers) => layers,
            Err(why) => {
                self.error = Some(why);
                return;
            }
        };
        let rel = match wanted {
            Some(name) => match layers.iter().find(|l| l.rel == name) {
                Some(layer) => layer.rel.clone(),
                None => match eh3dfile::choose(&layers, &name) {
                    Ok(layer) => layer.rel.clone(),
                    Err(why) => {
                        self.error = Some(why);
                        return;
                    }
                },
            },
            None if layers.len() > 1 => {
                self.error = None;
                let listed = layers
                    .iter()
                    .map(|l| {
                        let file = l.file_name();
                        let shown = if l.name == l.rel || l.name == file {
                            l.rel.clone()
                        } else {
                            format!("{file}  ({})", l.name)
                        };
                        (l.rel.clone(), shown)
                    })
                    .collect();
                self.asking = None;
                self.changed = None;
                self.choice = Some(LayerChoice::new(
                    Source::Project(path.to_path_buf()),
                    listed,
                ));
                return;
            }
            None => layers[0].rel.clone(),
        };
        match ProjectJob::open_at(&eh3dfile::KIT, path, "drill", Some(&rel)) {
            Ok(job) => {
                // the plan names the layer, and the dialogs stay in the folder of the project
                let shown = path.with_file_name(job.layer.file_name());
                if self.load_bytes(&shown, &job.layer.bytes) {
                    let names: Vec<String> = layers.iter().map(|l| l.rel.clone()).collect();
                    self.others = names.iter().filter(|n| **n != rel).cloned().collect();
                    if self.others.is_empty() {
                        self.warning = crate::summary::join_warnings(
                            Some(job.notice(self.lang.code())),
                            self.warning.take(),
                        );
                    } else {
                        self.say_layers(&names, &rel);
                        if job.out_of_date {
                            self.warning = crate::summary::join_warnings(
                                Some(job.notice(self.lang.code())),
                                self.warning.take(),
                            );
                        }
                    }
                    self.project = Some(job);
                } else if self.format_refused {
                    // read again with the format the person chooses: the same layer
                    self.wanted = Some((Some(path.to_path_buf()), rel));
                }
            }
            Err(why) => self.error = Some(why),
        }
    }

    /// Loads one drill layer of the job of a project, for a plan; the reason when it is not taken.
    pub fn load_layer(&mut self, project: &Path, layer: &JobFile) -> Result<(), String> {
        self.warning = None;
        if self.load_bytes(&project.with_file_name(layer.file_name()), &layer.bytes) {
            Ok(())
        } else {
            let why = self.error.clone().unwrap_or_default();
            Err(format!("{}: {why}", layer.rel))
        }
    }

    /// What keeping the plan would take away from the project (a signature), in the language of the screen; empty when there is nothing to ask. A project that cannot be read asks
    /// nothing: the write says why it cannot be done.
    pub fn signature_question(&mut self) -> Vec<String> {
        let Some(job) = &self.project else {
            return Vec::new();
        };
        let path = job.path.clone();
        match eh3dfile::signature_warnings(&path, &job.seen, self.lang.code()) {
            Ok(asked) => asked,
            Err(why) => {
                if suiteview::is_changed_refusal(&why) {
                    self.refused(&path, why);
                }
                Vec::new()
            }
        }
    }

    /// The window of a project that another program saved, while it is open.
    pub fn changed(&self) -> Option<&Changed> {
        self.changed.as_ref()
    }

    /// A write that failed. When the reason is that another program saved the project, it is said in the language of the screen and the screen offers to
    /// read it again, to save a copy under another name or to close.
    fn refused(&mut self, project: &Path, why: String) {
        if suiteview::is_changed_refusal(&why) {
            let changed = Changed::new(project);
            self.asking = None;
            self.warning = None;
            self.error = Some(changed.message(self.lang));
            self.changed = Some(changed);
        } else {
            self.error = Some(why);
        }
    }

    fn choose_changed(&mut self, choice: Choice) {
        let Some(mut changed) = self.changed.take() else {
            return;
        };
        match choice {
            Choice::Close => {}
            Choice::ReadAgain => {
                // the layer that was open is read again, without asking
                if let Some(job) = &self.project {
                    self.wanted = Some((Some(changed.path().to_path_buf()), job.layer.rel.clone()));
                }
                self.load_project(changed.path());
                // a project that cannot be read now is said, and the choice stays
                if let Some(why) = self.error.clone() {
                    changed.say(why);
                    self.changed = Some(changed);
                }
            }
            Choice::SaveAs => self.save_project_as(changed),
        }
    }

    /// Keeps the plan in a copy of the project under the name of the box, with every branch as it is now.
    fn save_project_as(&mut self, mut changed: Changed) {
        let Some(job) = self.project.clone() else {
            return;
        };
        let copy = match changed.copy(self.lang) {
            Ok(copy) => copy,
            Err(why) => {
                changed.say(why);
                self.changed = Some(changed);
                return;
            }
        };
        let mut moved = job.clone();
        moved.path = copy.clone();
        moved.seen = eh3dfile::mark_of(&eh3dfile::KIT, &copy).unwrap_or_default();
        self.project = Some(moved);
        self.error = None;
        self.ask_keep_plan();
        if let (None, Some(why)) = (&self.asking, self.error.clone()) {
            // a copy that could not be written to is not left behind
            let _ = std::fs::remove_file(&copy);
            self.project = Some(job);
            changed.say(why);
            self.changed = Some(changed);
        }
    }

    /// Keeps the plan as [`App::keep_plan`] does, but asks first when writing would remove a signature of the project: nothing is written unless the person agrees.
    pub fn ask_keep_plan(&mut self) {
        let asked = self.signature_question();
        if self.changed.is_some() {
            return;
        }
        if asked.is_empty() {
            self.keep_plan();
        } else {
            self.asking = Some(asked);
        }
    }

    /// The windows about the project alone, for the classic screens: the question of a write and the one of a project saved by another program.
    pub(crate) fn render_prompt(&self, s: &mut Screen) {
        if let Some(lines) = &self.asking {
            self.render_asking(s, lines);
        }
        if let Some(changed) = &self.changed {
            changed.render(s, self.lang);
        }
        if let Some(choice) = &self.choice {
            choice.render(s, self.lang);
        }
    }

    /// Whether the screen is asking to agree to a write into the project.
    pub fn is_asking(&self) -> bool {
        self.asking.is_some()
    }

    fn answer_asking(&mut self, write: bool) {
        if self.asking.take().is_some() && write {
            self.keep_plan();
        }
    }

    /// The question window: where it is, how wide it is and the columns of its two buttons.
    fn asking_layout(&self, lines: &[String]) -> (usize, usize, usize, usize, usize) {
        let yes = format!("[ {} ]", tr(self.lang, Text::BtnYes));
        let no = format!("[ {} ]", tr(self.lang, Text::BtnNo));
        let buttons = str_width(&yes) + 3 + str_width(&no);
        let w = (lines.iter().map(|l| str_width(l)).max().unwrap_or(0) + 4)
            .max(buttons + 4)
            .max(str_width(S::ConfirmTitle.tr(self.lang.code())) + 6)
            .min(COLS - 2);
        let h = lines.len() + 5;
        let x = (COLS - w) / 2;
        let at = x + (w.saturating_sub(buttons)) / 2;
        (x, 8, w, h, at)
    }

    fn render_asking(&self, s: &mut Screen, lines: &[String]) {
        let (x, y, w, h, at) = self.asking_layout(lines);
        s.window(x, y, w, h, S::ConfirmTitle.tr(self.lang.code()), WHITE, RED);
        for (i, line) in lines.iter().enumerate() {
            s.text(x + 2, y + 1 + i, line, WHITE, RED);
        }
        let yes = format!("[ {} ]", tr(self.lang, Text::BtnYes));
        let no = format!("[ {} ]", tr(self.lang, Text::BtnNo));
        s.text(at, y + h - 2, &yes, YELLOW, RED);
        s.text(at + str_width(&yes) + 3, y + h - 2, &no, YELLOW, RED);
    }

    /// A click while the screen asks: one of the two buttons answers, anything else is left alone.
    fn click_asking(&mut self, col: usize, row: usize) {
        let Some(lines) = &self.asking else {
            return;
        };
        let (_, y, _, h, at) = self.asking_layout(lines);
        let yes = str_width(&format!("[ {} ]", tr(self.lang, Text::BtnYes)));
        let no = str_width(&format!("[ {} ]", tr(self.lang, Text::BtnNo)));
        if row != y + h - 2 {
            return;
        }
        if (at..at + yes).contains(&col) {
            self.answer_asking(true);
        } else if (at + yes + 3..at + yes + 3 + no).contains(&col) {
            self.answer_asking(false);
        }
    }

    /// Keeps the plan of the layer of the project that is loaded in the branch `drillpro/` of the project, and says on the screen how it went. Nothing happens without a project.
    pub fn keep_plan(&mut self) {
        let Some(job) = self.project.clone() else {
            return;
        };
        let saved = self
            .plan_report()
            .and_then(|lines| eh3dfile::save_plan_since(&job.path, &job.seen, &job.layer, &lines));
        match saved {
            Ok(said) => {
                if let Some(open) = &mut self.project {
                    open.seen = eh3dfile::mark_of(&eh3dfile::KIT, &job.path).unwrap_or_default();
                }
                let name = eh3dfile::plan_name(&job.path, &job.layer);
                let code = self.lang.code();
                // a signature that the write removed is told first, in the language of the screen
                let (words, other) = eh3d_project::suiteview::notices(&said);
                let kept = ProjectJob::saved_notice(&name, code);
                let line = words
                    .iter()
                    .map(|w| w.text(code))
                    .chain(other)
                    .chain(std::iter::once(kept))
                    .collect::<Vec<_>>()
                    .join(". ");
                self.error = None;
                self.warning = Some(line);
            }
            Err(why) => self.refused(&job.path, why),
        }
    }

    /// Reads the drill file in `bytes`, named by `path`, and says whether it was taken.
    fn load_bytes(&mut self, path: &Path, bytes: &[u8]) -> bool {
        self.asking = None;
        self.changed = None;
        let text: String = bytes.iter().map(|&c| c as char).collect();
        // a file that is far too big, not text or with absurd numbers is turned down with its code and line before the reader sees it
        if let Err(problem) = crate::input_guard::check(crate::input_guard::InputKind::Ncd, &text) {
            self.error = Some(format!("{}: {problem}", tr(self.lang, Text::ErrRead)));
            return false;
        }
        // the size limits of the readers (kept in reader_limits.cfg of the shared crate): a file past a hard limit is refused, one past a warning limit is read and said
        // a file that does not declare its format is refused, unless the person has chosen how to read it
        match ncd::parse_as_limited(&text, self.drill_format, &ReaderLimits::default()) {
            Ok((file, _)) if !file.ignored.is_empty() => {
                // a slot or a routed move would vanish from the job: the file is not taken
                let first = &file.ignored[0];
                self.error = Some(format!(
                    "{}: {} (line {}: {})",
                    tr(self.lang, Text::IgnoredLines),
                    file.ignored.len(),
                    first.line,
                    first.text
                ));
            }
            Ok((file, verdict)) => {
                self.error = None;
                // what looks wrong in the work is said as soon as it is loaded (a unit that is probably wrong, a work far from the corner)
                let unit_mm = self
                    .settings
                    .as_ref()
                    .map_or(crate::ncd::MIL_MM, |m| m.unit.mm());
                let scale = self.settings.as_ref().map_or((1.0, 1.0), |m| m.scale);
                let holes = sort_holes(&file, Sorting::None);
                let looks_wrong = crate::summary::load_warning(
                    holes.iter().map(|h| {
                        (
                            h.x_mil as f64 * unit_mm * scale.0,
                            h.y_mil as f64 * unit_mm * scale.1,
                        )
                    }),
                    holes.len(),
                    self.settings.as_ref(),
                    &self.connection.tuning,
                    self.lang,
                );
                // a file that was read with the chosen format says so: with another format its holes would be elsewhere
                let unit_supposed = self
                    .drill_format
                    .filter(|_| !ncd::diagnose(&text).is_empty())
                    .map(|f| format!("{}: {}", tr(self.lang, Text::FormatChosen), f.name()));
                // a hole that is there twice is drilled twice unless the job is told to skip the repeats: say how many
                let repeats = crate::job::duplicate_holes(&holes);
                let repeated = (repeats > 0)
                    .then(|| format!("{}: {repeats}", tr(self.lang, Text::DuplicateHoles)));
                self.warning = crate::summary::join_warnings(
                    crate::summary::join_warnings(
                        crate::summary::join_warnings(
                            crate::summary::size_warning(verdict, self.lang),
                            looks_wrong,
                        ),
                        unit_supposed,
                    ),
                    repeated,
                );
                self.loaded = Some(Loaded {
                    path: path.to_path_buf(),
                    file,
                    content: crate::runlog::content_of(bytes),
                });
                return true;
            }
            Err(e) => {
                let mut why = format!(
                    "{}: {}",
                    tr(self.lang, Text::ErrRead),
                    crate::summary::refusal_message(&e, self.lang)
                );
                if e.code == Code::NcdFormatAssumed {
                    self.format_refused = true;
                    why = format!("{why}. {}", crate::drill_format::help(self.lang));
                }
                self.error = Some(why);
            }
        }
        false
    }

    pub(crate) fn refresh_entries(&mut self) {
        let mut v = vec![Entry {
            name: "..".into(),
            dir: true,
        }];
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            let mut items: Vec<Entry> = rd
                .flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    let dir = e.path().is_dir();
                    let lower = name.to_ascii_lowercase();
                    let ok = dir || lower.ends_with(".ncd") || lower.ends_with(".eh3d");
                    ok.then_some(Entry { name, dir })
                })
                .collect();
            items.sort_by(|a, b| {
                b.dir
                    .cmp(&a.dir)
                    .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            v.extend(items);
        }
        self.entries = v;
        self.sel = 0;
    }

    fn menu_items(&self) -> [(Text, Mode); 8] {
        [
            (Text::MenuLoad, Mode::FileDialog),
            (Text::MenuVectors, Mode::Vectors),
            (Text::MenuTools, Mode::Tools),
            (Text::MenuConfig, Mode::Config),
            (Text::MenuSort, Mode::Sort),
            (Text::MenuStart, Mode::Running),
            (Text::MenuLanguage, Mode::Language),
            (Text::MenuQuit, Mode::ConfirmQuit),
        ]
    }

    fn hotkey(&self, t: Text) -> char {
        tr(self.lang, t)
            .split('~')
            .nth(1)
            .and_then(|s| s.chars().next())
            .map_or('\0', |c| self.lang.hot_key(c))
    }

    /// Menu bar positions: `(x, width, text)` for each item.
    pub fn menu_layout(&self) -> Vec<(usize, usize, Text)> {
        let mut x = 1;
        self.menu_items()
            .iter()
            .map(|(t, _)| {
                let w = str_width(tr(self.lang, *t)) + 2;
                let r = (x, w, *t);
                x += w;
                r
            })
            .collect()
    }

    pub fn click(&mut self, col: usize, row: usize) {
        if let Some(changed) = &self.changed {
            if let Some(choice) = changed.click(col, row, self.lang) {
                self.choose_changed(choice);
            }
            return;
        }
        if self.asking.is_some() {
            return self.click_asking(col, row);
        }
        if let Some(choice) = &mut self.choice {
            let answer = choice.click(col, row);
            return self.answer_layer(answer);
        }
        if row != 0 || self.machine_job_running() {
            return;
        }
        let hit = self
            .menu_layout()
            .into_iter()
            .find(|&(x, w, _)| col >= x && col < x + w)
            .map(|(_, _, t)| t);
        if let Some(t) = hit {
            self.open(t);
        }
    }

    fn open(&mut self, t: Text) {
        let target = self
            .menu_items()
            .into_iter()
            .find(|(k, _)| *k == t)
            .map(|(_, m)| m);
        match target {
            Some(Mode::FileDialog) => {
                self.refresh_entries();
                self.mode = Mode::FileDialog;
            }
            Some(Mode::Running) => self.start(),
            Some(Mode::Tools) => {
                self.sel = 0;
                self.mode = Mode::Tools;
            }
            Some(Mode::Sort) => {
                self.sel = self.sorting_index();
                self.mode = Mode::Sort;
            }
            Some(Mode::Language) => {
                self.sel = self.lang as usize;
                self.mode = Mode::Language;
            }
            Some(m) => self.mode = m,
            None => {}
        }
    }

    /// Chooses how the job reaches the machine (see the connection file). `demo` runs on the simulator.
    pub fn set_connection(&mut self, connection: ConnectionConfig) {
        self.connection = connection;
    }

    /// Shows a problem found at start-up (for example a mistake in the connection file) on the main screen.
    pub fn set_error(&mut self, message: String) {
        self.error = Some(message);
    }

    fn sorting_index(&self) -> usize {
        [
            Sorting::None,
            Sorting::XFirst,
            Sorting::YFirst,
            Sorting::Special,
        ]
        .iter()
        .position(|&s| s == self.sorting)
        .unwrap_or(0)
    }

    /// The plan of the loaded drill file, made on paper with no machine and no connection: the same holes, tools and rack that a start would plan, the exact steps followed against
    /// the course of the machine file (none when the folder has no machine file) and the sanity checks, said in the language of the screen. The lines are always the same for the
    /// same files, so a program or a test can compare them with a stored copy. An error says why no plan could be made.
    pub fn plan_report(&self) -> Result<Vec<String>, String> {
        self.plan_report_with(false).map(|(lines, _)| lines)
    }

    /// Chooses how the holes of a file are ordered for the plan and the job.
    pub fn set_sorting(&mut self, sorting: Sorting) {
        self.sorting = sorting;
    }

    /// Sets what the form adds to a job (the vectors to do, the tools switched off, the repeats left out ...).
    pub fn set_job_options(&mut self, options: crate::job::JobOptions) {
        self.job_options = options;
    }

    /// The plan of `plan_report`, with a line for each tool (its holes and the travel of the drill between them) when `per_tool` is set, and whether the exact plan stays
    /// inside the course of every axis of the machine file (always true when the folder has no machine file). With `per_tool` off the lines are those of `plan_report`.
    pub fn plan_report_with(&self, per_tool: bool) -> Result<(Vec<String>, bool), String> {
        let l = self.loaded.as_ref().ok_or_else(|| {
            self.error
                .clone()
                .unwrap_or_else(|| "no drill file is loaded".to_string())
        })?;
        let unit_mm = self
            .settings
            .as_ref()
            .map_or(crate::ncd::MIL_MM, |m| m.unit.mm());
        let scale = self.settings.as_ref().map_or((1.0, 1.0), |m| m.scale);
        let offset = self.settings.as_ref().map_or((0.0, 0.0), |m| m.offset_mm);
        let mut area_options = self.job_options.clone();
        if area_options.clip_mm.is_none() {
            area_options.clip_mm = self
                .settings
                .as_ref()
                .map(|m| m.clip_mm)
                .filter(|c| c.0 > 0.0 && c.1 > 0.0);
        }
        let selection =
            crate::job::select_holes(&l.file, self.sorting, &area_options, unit_mm, scale, offset);
        let skipped = selection.skipped;
        let repeats = selection.duplicates;
        let job_holes: Vec<JobHole> = selection.holes;
        let tools: Vec<JobTool> = self
            .tools
            .iter()
            .map(|t| JobTool {
                number: t.number,
                extra_stroke_mm: t.extra_stroke_mm,
                feed_mm_min: t.feed_mm_min,
                spindle_rpm: t.spindle_rpm,
            })
            .collect();
        let lifts = self.level_lifts(&job_holes, offset)?;
        let mut used: Vec<u8> = job_holes.iter().map(|h| h.tool).collect();
        used.sort_unstable();
        used.dedup();
        let rack = crate::job::job_rack_for_tools(self.settings.as_ref(), &used, &self.job_options)
            .map_err(|why| why.message(self.lang))?;
        let (items, _marks) = plan_drill_job_marked(
            &self.job_machine(),
            &tools,
            &job_holes,
            &lifts,
            rack.as_ref(),
        );
        let summary = crate::summary::build(
            &items,
            &self.job_machine().geometry,
            self.settings.as_ref(),
            &self.connection.tuning,
            job_holes.iter().map(|h| (h.x_mm, h.y_mm)),
            job_holes.len(),
            used.len(),
        );
        let name = l
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut out = vec![
            format!("file: {name}"),
            format!("holes: {}", job_holes.len()),
            format!("tools: {}", used.len()),
            format!("steps: {}", items.len()),
            format!("left out: {skipped}"),
        ];
        if repeats > 0 {
            out.push(format!("repeats left out: {repeats}"));
        }
        out.extend(self.tool_warnings(&job_holes));
        if per_tool {
            for line in crate::job::tool_lines(&job_holes) {
                out.push(format!(
                    "tool {}: {} holes, {:.1} mm of travel",
                    line.tool, line.holes, line.travel_mm
                ));
            }
        }
        out.extend(summary.lines(self.lang));
        Ok((out, summary.within_course()))
    }

    /// The correction of Z of each hole from the height map (see [`crate::job::hole_lifts`]), or what to tell the person when the map cannot be used.
    fn level_lifts(&self, holes: &[JobHole], offset: (f64, f64)) -> Result<Vec<f64>, String> {
        let max = self.connection.tuning.level_max_lift_mm;
        crate::job::hole_lifts(self.job_options.table.as_ref(), offset, holes, max).map_err(|why| {
            match why {
                crate::job::LevelProblem::Uncovered { x_mm, y_mm } => format!(
                    "{} (X {x_mm:.1} Y {y_mm:.1} mm)",
                    tr(self.lang, Text::LevelUncovered)
                ),
                crate::job::LevelProblem::TooBig {
                    x_mm,
                    y_mm,
                    lift_mm,
                } => format!(
                    "{} (X {x_mm:.1} Y {y_mm:.1} mm: {lift_mm:.2} / {max:.2} mm)",
                    tr(self.lang, Text::LevelTooBig)
                ),
            }
        })
    }

    /// What the person should know about the tools of these holes before they are drilled: those the table does not give (also with no table at all)
    /// and the speeds the control unit cannot give. `None` when there is nothing to say.
    fn tool_warnings(&self, holes: &[JobHole]) -> Option<String> {
        let mut used: Vec<u8> = holes.iter().map(|h| h.tool).collect();
        used.sort_unstable();
        used.dedup();
        let of = |n: u8| self.tools.iter().find(|t| t.number == n);
        let missing: Vec<u8> = used.iter().copied().filter(|&n| of(n).is_none()).collect();
        let mut said = None;
        if !missing.is_empty() {
            let bad = self
                .tools_text
                .as_deref()
                .map(|t| tools::parse_report(t).1)
                .unwrap_or_default();
            let bad: Vec<(usize, String)> = bad.iter().map(|b| (b.line, b.text.clone())).collect();
            said = Some(crate::job::tool_defaults_message(
                tr(self.lang, Text::ToolDefaults),
                &missing,
                &bad,
            ));
        }
        // the server has its own spindle limits and says them itself
        if self.connection.kind != ConnectionKind::Server {
            let asked: Vec<(u8, u32)> = used
                .iter()
                .map(|&n| {
                    let rpm =
                        of(n).map_or(crate::job::default_tool(n).spindle_rpm, |t| t.spindle_rpm);
                    (n, rpm)
                })
                .collect();
            let other = crate::job::spindle_substitutes(&asked);
            if !other.is_empty() {
                let line = format!(
                    "{} {}",
                    tr(self.lang, Text::SpindleSpeeds),
                    other.join(", ")
                );
                said = crate::summary::join_warnings(said, Some(line));
            }
        }
        said
    }

    /// A job that moves a machine has not ended yet: the screen stays with it, where Esc stops it, and no other job is started.
    fn machine_job_running(&self) -> bool {
        self.run
            .as_ref()
            .and_then(|r| r.real.as_ref())
            .is_some_and(|r| !r.finished())
    }

    pub(crate) fn start(&mut self) {
        if self.machine_job_running() {
            return;
        }
        // a refusal or a warning of an earlier start is not the answer to this one
        self.warning = None;
        if std::mem::take(&mut self.stale) {
            if let Some(l) = &self.loaded {
                let name = l
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.error = Some(tr(self.lang, Text::StillLoaded).replace("{}", &name));
                return;
            }
        }
        if self.loaded.is_some() {
            self.error = None;
        }
        let Some(l) = &self.loaded else {
            self.mode = Mode::FileDialog;
            self.refresh_entries();
            return;
        };
        // without the machine file there is no table to keep the work in: a machine of this computer is not moved
        // the same with no file in the data folder: the values inside the program are those of another machine
        if (self.settings.is_none() || self.config_builtin)
            && self.connection.is_real()
            && self.connection.kind != ConnectionKind::Server
        {
            self.error = Some(tr(self.lang, Text::NoConfigFile).to_string());
            return;
        }
        // a closing or a place of the tool changer that cannot be right is turned down here with the sentence the server would give, before anything is planned
        // or sent to the server or to the node
        if let Err(problem) = crate::work_contract::check_rack_options(
            &self.job_options,
            crate::work_contract::MAX_RACK_PLACES,
        ) {
            self.error = Some(problem.to_string());
            return;
        }
        let unit_mm = self
            .settings
            .as_ref()
            .map_or(crate::ncd::MIL_MM, |m| m.unit.mm());
        let scale = self.settings.as_ref().map_or((1.0, 1.0), |m| m.scale);
        let offset = self.settings.as_ref().map_or((0.0, 0.0), |m| m.offset_mm);
        // with no area asked for, the table of the machine is the limit: nothing is sent outside it
        let mut area_options = self.job_options.clone();
        if area_options.clip_mm.is_none() {
            area_options.clip_mm = self
                .settings
                .as_ref()
                .map(|m| m.clip_mm)
                .filter(|c| c.0 > 0.0 && c.1 > 0.0);
        }
        let selection =
            crate::job::select_holes(&l.file, self.sorting, &area_options, unit_mm, scale, offset);
        let skipped = selection.skipped;
        let job_holes: Vec<JobHole> = selection.holes;
        let tools: Vec<JobTool> = self
            .tools
            .iter()
            .map(|t| JobTool {
                number: t.number,
                extra_stroke_mm: t.extra_stroke_mm,
                feed_mm_min: t.feed_mm_min,
                spindle_rpm: t.spindle_rpm,
            })
            .collect();
        // the tools of the job that the table does not give run with the cautious defaults (60000 rpm, 1000 mm/min, no extra stroke); the person is told which, and
        // the line that could not be read, if that is why
        self.warning = self.tool_warnings(&job_holes);
        // the height map is not sent to the server, which plans the job on a flat table: the job would not be as deep as the screen shows
        if self.connection.kind == ConnectionKind::Server && self.job_options.table.is_some() {
            self.error = Some(tr(self.lang, Text::LevelServer).to_string());
            return;
        }
        // on a table that was measured, each hole has the height of the table under it, from the place the work starts
        let lifts = match self.level_lifts(&job_holes, offset) {
            Ok(lifts) => lifts,
            Err(why) => {
                self.error = Some(why);
                return;
            }
        };
        let mut used: Vec<u8> = job_holes.iter().map(|h| h.tool).collect();
        used.sort_unstable();
        used.dedup();
        let rack = match crate::job::job_rack_for_tools(
            self.settings.as_ref(),
            &used,
            &self.job_options,
        ) {
            Ok(rack) => rack,
            Err(why) => {
                self.error = Some(why.message(self.lang));
                return;
            }
        };
        let (items, marks) = plan_drill_job_marked(
            &self.job_machine(),
            &tools,
            &job_holes,
            &lifts,
            rack.as_ref(),
        );
        let progress =
            Progress::new(&items, &marks).with_track(&items, &self.job_machine().geometry);
        // a machine that moves: the exact plan is followed on paper first, a plan that leaves the course is refused (when the tuning says so), and the
        // person sees the summary and accepts it before anything starts
        self.summary = None;
        if self.connection.is_real() {
            let tuning = self.connection.tuning;
            let mut used: Vec<u8> = job_holes.iter().map(|h| h.tool).collect();
            used.sort_unstable();
            used.dedup();
            let summary = crate::summary::build(
                &items,
                &self.job_machine().geometry,
                self.settings.as_ref(),
                &tuning,
                job_holes.iter().map(|h| (h.x_mm, h.y_mm)),
                job_holes.len(),
                used.len(),
            );
            if let Some(why) = summary.refusal(&crate::summary::limits(&tuning), self.lang) {
                self.summary_ok = false;
                self.error = Some(why);
                return;
            }
            if tuning.confirm_start && !self.summary_ok {
                let mut lines = summary.lines(self.lang);
                lines.extend(stroke_lines(self.lang, &self.tools, &used));
                lines.extend(self.warning.clone());
                self.summary = Some(lines);
                self.mode = Mode::ConfirmStart;
                return;
            }
        }
        self.summary_ok = false;
        let mut sim = Simulator::default();
        let (connected, real) = if self.connection.kind == ConnectionKind::Server {
            // the job goes to the EH3D server, which plans it again with the machine's constants and runs it on the machine's node
            let name = l
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let request =
                server_drill_request(&name, self.board_mm, &tools, &job_holes, &self.job_options);
            let setup = crate::server_link::Setup {
                offset_mm: offset,
                base_mm: self.job_machine().base_mm,
                // the request carries the thickness, so the server plans with this one
                board_mm: None,
                routing: false,
            };
            (
                true,
                Some(RealRun::start_on_server_checked(
                    self.connection.clone(),
                    request,
                    marks.clone(),
                    items.len(),
                    setup,
                )),
            )
        } else if self.connection.is_real() {
            let record = crate::runlog::Record::new(
                &self.data_dir,
                &self.connection.tuning,
                crate::runlog::Facts {
                    file: &l.path,
                    offset_mm: offset,
                    board_mm: self.board_mm,
                    unit: "holes",
                    marks: &marks,
                    left_out: skipped,
                    items: items.len(),
                    estimate_s: progress.total_seconds(),
                },
            )
            .map(|r| r.with_content(&l.content));
            (
                true,
                Some(RealRun::start_job(
                    self.connection.clone(),
                    items.clone(),
                    marks.clone(),
                    record,
                )),
            )
        } else {
            (connect(&mut sim).is_ok(), None)
        };
        self.run = Some(Run {
            items,
            next: 0,
            total_holes: job_holes.len(),
            done: 0,
            sim,
            connected,
            real,
            progress,
            plan: job_holes,
            skipped,
            waiting: None,
            item_clock: 0.0,
            pause_sounded: false,
            safe: marks,
            hold: Default::default(),
        });
        self.mode = Mode::Running;
    }

    /// Machine data for the job: from the configuration file when it was read, defaults otherwise.
    /// The next hand session of the Offset window runs over this link instead of the one of the connection, also in the demonstration (a simulator that is
    /// watched).
    pub fn set_teach_link(&mut self, link: Box<dyn crate::protocol::Transport + Send>) {
        self.teach_link = Some(link);
    }

    pub(crate) fn job_machine(&self) -> JobMachine {
        let mut machine = crate::job::job_machine(
            self.settings.as_ref(),
            self.geometry,
            &self.connection,
            self.board_mm,
        );
        // the thickness chosen in the window wins over the one of the machine file (the window starts with the file's)
        machine.board_mm = self.board_mm;
        machine
    }

    /// Advances the simulated job by up to `n` holes. Returns true while work remains.
    /// The sound of the end of the job, when it ended by itself (not stopped, not failed) and the machine file asks for one.
    pub(crate) fn play_finish_sound(&self) {
        let Some(run) = &self.run else {
            return;
        };
        let done = match &run.real {
            Some(real) => matches!(real.state(), RunState::Done),
            None => run.next >= run.items.len(),
        };
        if done {
            crate::protocol::sound::play(
                &self.connection.sound_finish,
                crate::protocol::sound::Cue::Finished,
            );
        }
    }

    /// The simulated job goes on by `dt` seconds of machine time: an item is done when the time it takes on the machine has passed.
    pub fn tick_seconds(&mut self, mut dt: f64) -> bool {
        for _ in 0..20_000 {
            if self.mode != Mode::Running {
                return false;
            }
            let Some(run) = self.run.as_mut() else {
                return false;
            };
            if run.waiting.is_some() || run.hold.resting() || run.real.is_some() {
                return self.tick(1);
            }
            let Some(item) = run.items.get(run.next) else {
                return false;
            };
            let dur = crate::progress::item_seconds(item);
            if run.item_clock + dt < dur {
                run.item_clock += dt;
                return true;
            }
            dt -= dur - run.item_clock;
            run.item_clock = 0.0;
            let more = self.tick(1);
            if !more || dt <= 0.0 {
                return more;
            }
        }
        true
    }

    pub fn tick(&mut self, n: usize) -> bool {
        if self.mode != Mode::Running {
            return false;
        }
        let ask = self.job_options.ask_operator;
        let tool_sound = self.connection.sound_tool_change.clone();
        let stops_spindle = self.connection.tuning.pause_stops_spindle;
        let Some(run) = self.run.as_mut() else {
            return false;
        };
        if run.waiting.is_some() || (run.real.is_none() && run.hold.resting()) {
            return true;
        }
        if let Some(real) = &run.real {
            // the machine asks for a tool: the sound is played once for each dialog
            let asks = matches!(real.state(), RunState::WaitPause(Pause::ToolChange { .. }));
            if asks && !run.pause_sounded {
                crate::protocol::sound::play(&tool_sound, crate::protocol::sound::Cue::ToolChange);
            }
            run.pause_sounded = asks;
            let (next, _) = real.progress();
            run.next = next;
            run.done = run.progress.units_done(next);
            return !real.finished();
        }
        for _ in 0..n {
            let Some(item) = run.items.get(run.next) else {
                return false;
            };
            match item {
                Item::Steps(_) | Item::Search(_) | Item::Seek(_) | Item::Latch(_) => {
                    crate::progress::play(&mut run.sim, item);
                }
                // The operator's dialogs are asked for when the front end wants them and confirmed at once otherwise; there is
                // nothing to unstick, and the simulator has no spindle.
                Item::Pause(p) if ask => {
                    if matches!(p, Pause::ToolChange { .. }) {
                        crate::protocol::sound::play(
                            &tool_sound,
                            crate::protocol::sound::Cue::ToolChange,
                        );
                    }
                    run.waiting = Some(*p);
                    run.next += 1;
                    run.done = run.progress.units_done(run.next);
                    return true;
                }
                Item::Pause(_) | Item::Unstick(_) | Item::Spindle { .. } => {}
            }
            run.next += 1;
            run.done = run.progress.units_done(run.next);
            if run
                .hold
                .item_done(run.next - 1, &run.safe, run.items.len(), stops_spindle)
            {
                return true;
            }
        }
        run.next < run.items.len()
    }

    /// Where the running job is with respect to a pause.
    pub fn hold(&self) -> crate::hold::Hold {
        self.run.as_ref().map_or(crate::hold::Hold::Off, |r| {
            crate::hold::hold_of(r.real.as_ref(), &r.hold)
        })
    }

    /// Asks the running job to pause at the end of the hole it is on.
    pub fn pause_job(&mut self) {
        if let Some(r) = self.run.as_mut() {
            crate::hold::pause(r.real.as_ref(), &mut r.hold);
        }
    }

    /// Takes back a pause that has not happened yet, or goes on from one that has.
    pub fn resume_job(&mut self) {
        if let Some(r) = self.run.as_mut() {
            crate::hold::resume(r.real.as_ref(), &mut r.hold);
        }
    }

    pub fn handle(&mut self, input: Input) {
        if let Some(changed) = &mut self.changed {
            if let Some(choice) = changed.input(input) {
                self.choose_changed(choice);
            }
            return;
        }
        if self.asking.is_some() {
            // a signature is removed only by a clear yes: Enter and Esc leave the project as it is
            match input {
                Input::Char('y' | 'Y' | 's' | 'S' | 'j' | 'J' | 'o' | 'O') => {
                    self.answer_asking(true)
                }
                Input::Enter | Input::Esc | Input::Char(_) => self.answer_asking(false),
                _ => {}
            }
            return;
        }
        if let Some(choice) = &mut self.choice {
            let answer = choice.input(input);
            self.answer_layer(answer);
            return;
        }
        if let Input::Alt(c) = input {
            if self.machine_job_running() {
                return;
            }
            let c = self.lang.hot_key(c);
            let hit = self
                .menu_items()
                .into_iter()
                .find(|(t, _)| self.hotkey(*t) == c)
                .map(|(t, _)| t);
            if let Some(t) = hit {
                self.open(t);
            }
            return;
        }
        match self.mode.clone() {
            Mode::Main => {}
            Mode::FileDialog => self.key_file_dialog(input),
            Mode::Sort => self.key_list(input, 4, |a, i| {
                a.sorting = [
                    Sorting::None,
                    Sorting::XFirst,
                    Sorting::YFirst,
                    Sorting::Special,
                ][i];
            }),
            Mode::Language => self.key_list(input, Lang::ALL.len(), |a, i| a.lang = Lang::ALL[i]),
            Mode::ConfirmQuit => match input {
                Input::Enter | Input::Char('y' | 'Y' | 's' | 'S' | 'j' | 'J' | 'o' | 'O') => {
                    self.quit = true
                }
                Input::Esc | Input::Char(_) => self.mode = Mode::Main,
                _ => {}
            },
            Mode::ConfirmStart => match input {
                Input::Enter => self.accept_summary(),
                Input::Esc => self.decline_summary(),
                _ => {}
            },
            Mode::Running => {
                if matches!(input, Input::Char('p' | 'P')) {
                    match self.hold() {
                        crate::hold::Hold::Off => self.pause_job(),
                        crate::hold::Hold::Asked => self.resume_job(),
                        _ => {}
                    }
                    return;
                }
                if let Some(r) = self.run.as_mut() {
                    if input == Input::Enter && r.real.is_none() && r.hold.resting() {
                        r.hold.confirm();
                        return;
                    }
                }
                let live = self.run.as_ref().and_then(|r| r.real.as_ref());
                match (live, input) {
                    // A job on the real machine: Enter answers a dialog, Esc stops it, and once it has ended Esc leaves.
                    (Some(real), Input::Enter) => real.confirm(),
                    (Some(real), Input::Esc) if !real.may_leave() => real.cancel(),
                    (_, Input::Esc) => {
                        self.mode = Mode::Main;
                        self.run = None;
                    }
                    _ => {}
                }
            }
            Mode::Format => {
                let last = crate::drill_format::choices(self.drill_format).len() - 1;
                match input {
                    Input::Up => self.sel = self.sel.saturating_sub(1),
                    Input::Down => self.sel = (self.sel + 1).min(last),
                    Input::Enter => self.accept_format(),
                    Input::Esc => {
                        self.format_path = None;
                        self.mode = Mode::Main;
                    }
                    _ => {}
                }
            }
            // the format of the drill files that declare none can be changed from the configuration at any time
            Mode::Config if matches!(input, Input::Char('f' | 'F')) => {
                self.format_path = None;
                self.sel = crate::drill_format::choices(self.drill_format)
                    .iter()
                    .position(|c| *c == self.drill_format)
                    .unwrap_or(0);
                self.mode = Mode::Format;
            }
            Mode::Tools if matches!(input, Input::PageUp | Input::PageDown) => {
                let last = self.tools.len().saturating_sub(1) / TOOL_ROWS;
                self.sel = if input == Input::PageUp {
                    self.sel.min(last).saturating_sub(1)
                } else {
                    (self.sel + 1).min(last)
                };
            }
            Mode::Vectors | Mode::Tools | Mode::Config => {
                if matches!(input, Input::Esc | Input::Enter) {
                    self.mode = Mode::Main;
                }
            }
        }
    }

    fn key_list(&mut self, input: Input, len: usize, apply: impl Fn(&mut App, usize)) {
        match input {
            Input::Up => self.sel = self.sel.saturating_sub(1),
            Input::Down => self.sel = (self.sel + 1).min(len - 1),
            Input::Enter => {
                let i = self.sel;
                apply(self, i);
                self.mode = Mode::Main;
            }
            Input::Esc => self.mode = Mode::Main,
            _ => {}
        }
    }

    fn key_file_dialog(&mut self, input: Input) {
        match input {
            Input::Up => self.sel = self.sel.saturating_sub(1),
            Input::Down => self.sel = (self.sel + 1).min(self.entries.len().saturating_sub(1)),
            Input::PageUp => self.sel = self.sel.saturating_sub(10),
            Input::PageDown => self.sel = (self.sel + 10).min(self.entries.len().saturating_sub(1)),
            Input::Esc => self.mode = Mode::Main,
            Input::Enter => {
                let Some(e) = self.entries.get(self.sel) else {
                    return;
                };
                if e.dir {
                    if e.name == ".." {
                        if let Some(p) = self.dir.parent() {
                            self.dir = p.to_path_buf();
                        }
                    } else {
                        self.dir = self.dir.join(&e.name);
                    }
                    self.refresh_entries();
                } else {
                    let path = self.dir.join(&e.name);
                    self.load_file(&path);
                    self.mode = if self.error.is_none() {
                        Mode::Vectors
                    } else {
                        Mode::Main
                    };
                    self.offer_drill_format(&path);
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ rendering

    pub fn render(&self, s: &mut Screen) {
        *s = Screen::default();
        s.fill(0, 0, COLS, ROWS, ' ', BLUE, BLUE);
        self.render_menu(s);
        self.render_info(s);
        match self.mode {
            Mode::Main => {}
            Mode::FileDialog => self.render_files(s),
            Mode::Vectors => self.render_vectors(s),
            Mode::Tools => self.render_tools(s),
            Mode::Config => self.render_config(s),
            Mode::Sort => self.render_list(s, Text::TitleSort, &self.sort_labels()),
            Mode::Language => {
                let names: Vec<String> = Lang::ALL
                    .iter()
                    .map(|l| l.native_name().to_string())
                    .collect();
                self.render_list(s, Text::TitleLanguage, &names)
            }
            Mode::Running => self.render_run(s),
            Mode::Format => {
                let names: Vec<String> = crate::drill_format::choices(self.drill_format)
                    .into_iter()
                    .map(|c| crate::drill_format::label(self.lang, c))
                    .collect();
                self.render_list(s, Text::FormatTitle, &names);
            }
            Mode::ConfirmQuit => self.render_quit(s),
            Mode::ConfirmStart => self.render_summary(s),
        }
        self.render_prompt(s);
        s.fill(0, ROWS - 1, COLS, 1, ' ', BLACK, MENU_BG);
        s.text(1, ROWS - 1, tr(self.lang, Text::StatusMain), BLACK, MENU_BG);
    }

    fn render_menu(&self, s: &mut Screen) {
        s.fill(0, 0, COLS, 1, ' ', BLACK, MENU_BG);
        for (x, _, t) in self.menu_layout() {
            s.text(x, 0, " ", BLACK, MENU_BG);
            s.hot_text(x + 1, 0, tr(self.lang, t), BLACK, RED, MENU_BG);
        }
    }

    fn render_info(&self, s: &mut Screen) {
        s.text(2, 2, "DRILLPRO", YELLOW, BLUE);
        s.text(2, 3, "Bungard CCD", LIGHT_CYAN, BLUE);
        let msg = match (&self.error, &self.loaded) {
            (Some(e), _) => crate::texts::failure_text(self.lang, e),
            (None, Some(l)) => format!("{}: {}", tr(self.lang, Text::LblFile), l.path.display()),
            (None, None) => tr(self.lang, Text::NoFile).to_string(),
        };
        s.text(2, 5, &msg, WHITE, BLUE);
        if let (Some(_), Some(said), None) = (&self.project, &self.warning, &self.error) {
            s.text(2, 6, said, YELLOW, BLUE);
        }
        if self.connection.is_real() {
            // A connection other than demo: the job moves the real machine. Say so, in red, with where it goes.
            let line = tr(self.lang, Text::RealMachine).replace("{}", &self.connection.describe());
            s.text(2, 7, &line, WHITE, RED);
            s.text(2, 8, tr(self.lang, Text::RealStop), LIGHT_RED, BLUE);
        } else {
            s.text(2, 7, tr(self.lang, Text::SimOnly), YELLOW, BLUE);
            s.text(2, 8, tr(self.lang, Text::Uncalibrated), LIGHT_RED, BLUE);
        }
    }

    fn render_files(&self, s: &mut Screen) {
        let (x, y, w, h) = (14, 3, 52, 19);
        s.window(
            x,
            y,
            w,
            h,
            tr(self.lang, Text::TitleSelectFile),
            BLACK,
            WIN_BG,
        );
        let dir = self.dir.display().to_string();
        let shown: String = dir
            .chars()
            .rev()
            .take(w - 6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        s.text(x + 2, y + 1, &shown, BLUE, WIN_BG);
        let rows = h - 4;
        let top = self.sel.saturating_sub(rows - 1);
        for (i, e) in self.entries.iter().enumerate().skip(top).take(rows) {
            let label = if e.dir {
                format!("[{}]", e.name)
            } else {
                e.name.clone()
            };
            let (fg, bg) = if i == self.sel {
                (WHITE, BLACK)
            } else {
                (BLACK, WIN_BG)
            };
            s.fill(x + 2, y + 2 + i - top, w - 4, 1, ' ', fg, bg);
            s.text(x + 2, y + 2 + i - top, &label, fg, bg);
        }
    }

    fn render_vectors(&self, s: &mut Screen) {
        let (x, y, w, h) = (4, 2, 72, 22);
        s.window(x, y, w, h, tr(self.lang, Text::TitleVectors), BLACK, WIN_BG);
        let Some(l) = &self.loaded else {
            s.text(x + 2, y + 2, tr(self.lang, Text::NoFile), BLACK, WIN_BG);
            return;
        };
        let holes = sort_holes(&l.file, self.sorting);
        let b = bounds_mm(&holes);
        let (bw, bh) = b.map_or((0.0, 0.0), |b| (b.2 - b.0, b.3 - b.1));
        let name = l
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let info = [
            (Text::LblFile, name),
            (Text::LblHoles, holes.len().to_string()),
            (Text::LblToolsUsed, l.file.tools.len().to_string()),
            (Text::LblSize, format!("{bw:.1} x {bh:.1}")),
            (Text::LblTravel, format!("{:.0}", travel_mm(&holes))),
            (
                Text::LblSorting,
                self.sort_labels()[self.sorting_index()].clone(),
            ),
        ];
        for (i, (k, v)) in info.iter().enumerate() {
            s.text(
                x + 2 + (i % 2) * 34,
                y + 1 + i / 2,
                &format!("{}: {v}", tr(self.lang, *k)),
                BLACK,
                WIN_BG,
            );
        }
        // Plot area: cells are about twice as tall as wide.
        let (px, py, pw, ph) = (x + 2, y + 5, w - 4, h - 7);
        s.fill(px, py, pw, ph, ' ', WHITE, BLACK);
        if let Some(b) = b {
            let sx = if bw > 0.0 { (pw - 1) as f64 / bw } else { 1.0 };
            let sy = if bh > 0.0 { (ph - 1) as f64 / bh } else { 1.0 };
            let scale = sx.min(sy * 2.0);
            for h in &holes {
                let cx = ((h.x_mm() - b.0) * scale).round() as usize;
                let cy = ((h.y_mm() - b.1) * scale / 2.0).round() as usize;
                if cx < pw && cy < ph {
                    let idx = l.file.tools.iter().position(|&t| t == h.tool).unwrap_or(0);
                    let glyph = char::from_digit((idx % 35 + 1) as u32, 36)
                        .unwrap_or('#')
                        .to_ascii_uppercase();
                    s.put(
                        px + cx,
                        py + ph - 1 - cy,
                        glyph,
                        [LIGHT_GREEN, LIGHT_CYAN, YELLOW, LIGHT_RED, WHITE][idx % 5],
                        BLACK,
                    );
                }
            }
        }
    }

    fn render_tools(&self, s: &mut Screen) {
        let (x, y, w, h) = (8, 3, 64, 19);
        s.window(x, y, w, h, tr(self.lang, Text::TitleTools), BLACK, WIN_BG);
        if !self.tools_found {
            s.text(x + 2, y + 2, tr(self.lang, Text::NoToolFile), RED, WIN_BG);
            return;
        }
        let cols = [
            (x + 2, Text::ColTool),
            (x + 12, Text::ColStroke),
            (x + 28, Text::ColFeed),
            (x + 46, Text::ColSpindle),
        ];
        for (cx, t) in cols {
            s.text(cx, y + 1, tr(self.lang, t), BLUE, WIN_BG);
        }
        let pages = self.tools.len().div_ceil(TOOL_ROWS).max(1);
        let page = self.sel.min(pages - 1);
        if pages > 1 {
            s.text(
                x + w - 14,
                y + h - 1,
                &format!("PgUp/PgDn {}/{pages}", page + 1),
                BLACK,
                WIN_BG,
            );
        }
        for (i, t) in self
            .tools
            .iter()
            .skip(page * TOOL_ROWS)
            .take(TOOL_ROWS)
            .enumerate()
        {
            let r = y + 2 + i;
            s.text(x + 2, r, &format!("{:02}", t.number), BLACK, WIN_BG);
            s.text(
                x + 12,
                r,
                &format!("{:.1}", t.extra_stroke_mm),
                BLACK,
                WIN_BG,
            );
            s.text(x + 28, r, &t.feed_mm_min.to_string(), BLACK, WIN_BG);
            s.text(x + 46, r, &t.spindle_rpm.to_string(), BLACK, WIN_BG);
        }
    }

    fn render_config(&self, s: &mut Screen) {
        let (x, y, w, h) = (10, 5, 60, 12);
        s.window(x, y, w, h, tr(self.lang, Text::TitleConfig), BLACK, WIN_BG);
        s.text(
            x + 2,
            y + 9,
            &format!(
                "{}: {}",
                tr(self.lang, Text::LblLink),
                self.connection.describe()
            ),
            BLACK,
            WIN_BG,
        );
        s.text(
            x + 2,
            y + 10,
            &format!(
                "F  {}: {}",
                tr(self.lang, Text::FormatLabel),
                crate::drill_format::label(self.lang, self.drill_format)
            ),
            BLACK,
            WIN_BG,
        );
        let Some(c) = &self.config else {
            s.text(x + 2, y + 2, tr(self.lang, Text::NoConfigFile), RED, WIN_BG);
            return;
        };
        let rows = [
            ("Serial", c.serial_number.as_str()),
            ("Version", c.version.as_str()),
            (tr(self.lang, Text::Directory), c.directory.as_str()),
            ("Ext.", c.default_extension.as_str()),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            s.text(x + 2, y + 2 + i, &format!("{k}: {v}"), BLACK, WIN_BG);
        }
        let n = c.values.len();
        if n >= 2 {
            let port = ["COM1", "COM2", "COM3", "COM4", "DEMO"]
                .get(c.values[n - 2].parse::<usize>().unwrap_or(9))
                .copied()
                .unwrap_or("?");
            let baud = ["9600", "19200", "38400"]
                .get(c.values[n - 1].parse::<usize>().unwrap_or(9))
                .copied()
                .unwrap_or("?");
            s.text(
                x + 2,
                y + 7,
                &format!("{}: {port}  {baud} 8N1", tr(self.lang, Text::LblSerial)),
                BLACK,
                WIN_BG,
            );
        }
    }

    fn sort_labels(&self) -> Vec<String> {
        [Text::SortNone, Text::SortX, Text::SortY, Text::SortSpecial]
            .iter()
            .map(|t| tr(self.lang, *t).to_string())
            .collect()
    }

    fn render_list(&self, s: &mut Screen, title: Text, items: &[String]) {
        let w = items
            .iter()
            .map(|i| str_width(i))
            .max()
            .unwrap_or(10)
            .max(str_width(tr(self.lang, title)))
            + 6;
        // a long list (the languages) shows the rows around the selection
        let shown = items.len().min(ROWS - 8);
        let first = self.sel.saturating_sub(shown - 1).min(items.len() - shown);
        let first = if self.sel < first + shown {
            first
        } else {
            self.sel + 1 - shown
        };
        let h = shown + 4;
        let x = (COLS - w) / 2;
        let y = (ROWS - h) / 2;
        s.window(x, y, w, h, tr(self.lang, title), BLACK, WIN_BG);
        for (row, (i, it)) in items.iter().enumerate().skip(first).take(shown).enumerate() {
            let (fg, bg) = if i == self.sel {
                (WHITE, BLACK)
            } else {
                (BLACK, WIN_BG)
            };
            s.fill(x + 2, y + 2 + row, w - 4, 1, ' ', fg, bg);
            s.text(x + 3, y + 2 + row, it, fg, bg);
        }
    }

    fn render_run(&self, s: &mut Screen) {
        // a job on the server has more lines: the excesses of the spindle it cut, what the node of the head says, the chaining it did not do and the
        // warnings of the server about the request
        let h = if self.connection.kind == ConnectionKind::Server {
            14 + crate::work_contract::WARNING_ROWS
        } else {
            11
        };
        let (x, y, w) = (12, 6, 56);
        s.window(
            x,
            y,
            w,
            h,
            tr(self.lang, Text::TitleDrilling),
            BLACK,
            WIN_BG,
        );
        let Some(r) = &self.run else { return };
        let total = r.total_holes;
        let real = r.real.as_ref().map(|x| x.state());
        // the share of the job done and the time left follow the time the items take on the machine, not the count of holes
        let (fraction, left) = r.time_progress();
        let status = match &real {
            Some(RunState::Connecting) => tr(self.lang, Text::Connecting).to_string(),
            Some(RunState::Running) => tr(self.lang, Text::Drilling).to_string(),
            Some(RunState::WaitPause(Pause::ToolChange { tool })) => {
                tr(self.lang, Text::WaitToolChange).replace("{}", &tool.to_string())
            }
            Some(RunState::WaitPause(Pause::SpindleStart)) => {
                tr(self.lang, Text::WaitSpindle).to_string()
            }
            Some(RunState::Paused { .. } | RunState::SpindleRestarted) => String::new(),
            Some(RunState::Done) => tr(self.lang, Text::Done).to_string(),
            Some(RunState::Cancelled) => tr(self.lang, Text::Stopped).to_string(),
            Some(RunState::Failed(_)) => tr(self.lang, Text::LinkFailed).to_string(),
            None if !r.connected => tr(self.lang, Text::Connecting).to_string(),
            None if r.next < r.items.len() => tr(self.lang, Text::Drilling).to_string(),
            None => tr(self.lang, Text::Done).to_string(),
        };
        // a pause says so instead, except on a server job, which cannot be paused and says nothing unless asked
        let hold = self.hold();
        let status = match crate::hold::status_text(self.lang, hold) {
            Some(line) if hold != crate::hold::Hold::Impossible => line.to_string(),
            _ => status,
        };
        let silent = r.real.as_ref().and_then(|x| x.link_line(self.lang));
        let status = silent.map_or(status, str::to_string);
        let attention = matches!(
            real,
            Some(RunState::WaitPause(_)) | Some(RunState::Failed(_))
        ) || matches!(
            hold,
            crate::hold::Hold::Paused { .. } | crate::hold::Hold::SpindleRestarted
        ) || silent.is_some();
        // a failure takes two lines, so its status moves up one
        let failed = matches!(real, Some(RunState::Failed(_)));
        s.text(
            x + 2,
            if failed { y + 1 } else { y + 2 },
            &status,
            if attention { RED } else { BLACK },
            WIN_BG,
        );
        if let Some(RunState::Failed(why)) = &real {
            let lines = crate::texts::failure_lines(self.lang, why, w - 4, 2);
            for (row, line) in lines.iter().enumerate() {
                s.text(x + 2, y + 2 + row, line, RED, WIN_BG);
            }
        }
        s.text(
            x + 2,
            y + 4,
            &format!(
                "{}: {} / {} ({} %)",
                tr(self.lang, Text::LblProgress),
                r.done,
                total,
                (fraction * 100.0).floor() as u32
            ),
            BLACK,
            WIN_BG,
        );
        let bar = w - 6;
        let filled = (bar as f64 * fraction).round() as usize;
        s.fill(x + 3, y + 5, bar, 1, '░', DARK_GRAY, WIN_BG);
        s.fill(x + 3, y + 5, filled.min(bar), 1, '█', BLUE, WIN_BG);
        if left > 0.0 {
            s.text(
                x + 2,
                y + 6,
                &format!(
                    "{}: {}",
                    tr(self.lang, Text::LblLeft),
                    crate::summary::clock(left)
                ),
                BLACK,
                WIN_BG,
            );
        }
        if real.is_some() {
            s.text(
                x + 2,
                y + 7,
                &format!(
                    "{}: {} / {}",
                    tr(self.lang, Text::LblItems),
                    r.next,
                    r.items.len()
                ),
                BLACK,
                WIN_BG,
            );
            s.text(
                x + 2,
                y + 8,
                &format!(
                    "{}: {}",
                    tr(self.lang, Text::LblLink),
                    self.connection.describe()
                ),
                BLACK,
                WIN_BG,
            );
            let done = real.as_ref().is_some_and(RunState::finished);
            if !done {
                s.text(
                    x + 2,
                    y + 9,
                    tr(self.lang, Text::KeyStop),
                    DARK_GRAY,
                    WIN_BG,
                );
                s.text(
                    x + 32,
                    y + 9,
                    crate::hold::key_text(self.lang, hold),
                    DARK_GRAY,
                    WIN_BG,
                );
            }
            if let Some(notes) = r.real.as_ref().map(|x| x.server_notes()) {
                if let Some(line) = notes.spindle_line() {
                    let text = format!("{} {line}", tr(self.lang, Text::SpindleLimit));
                    let shown: String = text.chars().take(w - 4).collect();
                    s.text(x + 2, y + 10, &shown, RED, WIN_BG);
                }
                if let Some(line) = notes.head_line() {
                    let label = tr(self.lang, Text::ColSpindle);
                    let label = label.split(" (").next().unwrap_or(label);
                    let text = format!("{label}: {line}");
                    s.text(x + 2, y + 11, &text, BLACK, WIN_BG);
                }
                if notes.chain_dropped {
                    let text: String = tr(self.lang, Text::ChainDropped)
                        .chars()
                        .take(w - 4)
                        .collect();
                    s.text(x + 2, y + 12, &text, RED, WIN_BG);
                }
                for (row, line) in crate::work_contract::warning_lines(
                    &notes.warnings,
                    self.lang,
                    w - 4,
                    crate::work_contract::WARNING_ROWS,
                )
                .iter()
                .enumerate()
                {
                    s.text(x + 2, y + 13 + row, line, RED, WIN_BG);
                }
            }
        } else {
            s.text(
                x + 2,
                y + 7,
                &format!(
                    "{}: {:.1}",
                    tr(self.lang, Text::LblTime),
                    r.sim.elapsed_us as f64 / 1e6
                ),
                BLACK,
                WIN_BG,
            );
            s.text(
                x + 2,
                y + 8,
                &format!("{} B", r.sim.sent.len()),
                BLACK,
                WIN_BG,
            );
        }
    }

    /// The person accepted the summary: the job starts.
    pub(crate) fn accept_summary(&mut self) {
        self.summary_ok = true;
        self.summary = None;
        self.mode = Mode::Main;
        self.start();
    }

    /// The person did not accept the summary: nothing starts.
    pub(crate) fn decline_summary(&mut self) {
        self.summary_ok = false;
        self.summary = None;
        self.mode = Mode::Main;
    }

    fn render_summary(&self, s: &mut Screen) {
        let Some(lines) = &self.summary else {
            return;
        };
        let buttons = format!(
            "[ {} ]   [ {} ]",
            tr(self.lang, Text::BtnStartJob),
            tr(self.lang, Text::BtnCancel)
        );
        let w = (lines.iter().map(|l| str_width(l)).max().unwrap_or(0) + 4)
            .max(str_width(&buttons) + 4)
            .min(COLS - 2);
        let h = lines.len() + 5;
        let (x, y) = ((COLS - w) / 2, 3);
        s.window(x, y, w, h, tr(self.lang, Text::SumTitle), WHITE, BLUE);
        for (i, l) in lines.iter().skip(1).enumerate() {
            s.text(x + 2, y + 1 + i, l, WHITE, BLUE);
        }
        s.text_centered(y + h - 2, x, w, &buttons, YELLOW, BLUE);
    }

    fn render_quit(&self, s: &mut Screen) {
        let q = tr(self.lang, Text::QuitAsk);
        let w = str_width(q) + 8;
        let (x, y, h) = ((COLS - w) / 2, 10, 6);
        s.window(x, y, w, h, tr(self.lang, Text::TitleQuit), WHITE, RED);
        s.text_centered(y + 2, x, w, q, WHITE, RED);
        let buttons = format!(
            "[ {} ]   [ {} ]",
            tr(self.lang, Text::BtnYes),
            tr(self.lang, Text::BtnNo)
        );
        s.text_centered(y + 4, x, w, &buttons, YELLOW, RED);
    }
}

impl TextApp for App {
    fn save_project(&mut self) {
        if matches!(self.mode, Mode::Main | Mode::Vectors)
            && self.asking.is_none()
            && self.changed.is_none()
        {
            self.ask_keep_plan();
        }
    }

    fn handle(&mut self, input: Input) {
        App::handle(self, input)
    }
    fn click(&mut self, col: usize, row: usize) {
        App::click(self, col, row)
    }
    fn tick(&mut self) -> bool {
        App::tick(self, 1)
    }
    fn render(&self, screen: &mut Screen) {
        App::render(self, screen)
    }
    fn lang(&self) -> Lang {
        self.lang
    }
    fn wants_quit(&self) -> bool {
        self.quit
    }

    fn keep_open(&mut self) -> bool {
        self.quit = false;
        if matches!(self.mode, Mode::ConfirmQuit) {
            self.mode = Mode::Main;
        }
        true
    }
}

/// What the confirmation of a real machine says about the stroke: every tool of the job with how far its tip goes below the board (0.00: only to its
/// underside, so the holes may not go right through).
fn stroke_lines(lang: Lang, tools: &[Tool], used: &[u8]) -> Vec<String> {
    used.chunks(4)
        .map(|four| {
            let each: Vec<String> = four
                .iter()
                .map(|&n| {
                    let extra = tools
                        .iter()
                        .find(|t| t.number == n)
                        .map_or(0.0, |t| t.extra_stroke_mm);
                    format!("T{n} {extra:.2}")
                })
                .collect();
            format!("{}: {}", tr(lang, Text::ColStroke), each.join("  "))
        })
        .collect()
}

#[cfg(test)]
mod stroke_line_tests {
    use super::*;

    #[test]
    fn the_confirmation_says_the_stroke_of_every_tool() {
        let tools = vec![Tool {
            number: 1,
            extra_stroke_mm: 0.5,
            feed_mm_min: 1000,
            spindle_rpm: 60000,
        }];
        assert_eq!(
            stroke_lines(Lang::En, &tools, &[1, 2, 3, 4, 5]),
            [
                "Stroke (mm): T1 0.50  T2 0.00  T3 0.00  T4 0.00",
                "Stroke (mm): T5 0.00",
            ]
        );
    }
}

/// The job as the server's interface takes it. The holes are those the program chose (the tools that are switched off and the holes already done are
/// left out of them); the switched-off tools go along too (`options.skip_tools`), so the server leaves them out by itself and shows them in the view of the job.
/// When the job is one of a chain on the tool changer (`options.rack_*`) the request carries it as a versioned `rack` field; without chaining it is the
/// request of the first version.
pub fn server_drill_request(
    name: &str,
    board_mm: f64,
    tools: &[JobTool],
    holes: &[JobHole],
    options: &crate::job::JobOptions,
) -> serde_json::Value {
    let request = serde_json::json!({
        "kind": "drill",
        "name": name,
        "board_mm": board_mm,
        "tools": tools.iter().map(|t| serde_json::json!({
            "number": t.number,
            "extra_stroke_mm": t.extra_stroke_mm,
            "feed_mm_min": t.feed_mm_min,
            "spindle_rpm": t.spindle_rpm,
        })).collect::<Vec<_>>(),
        "holes": holes.iter().map(|h| serde_json::json!({
            "tool": h.tool, "x_mm": h.x_mm, "y_mm": h.y_mm,
        })).collect::<Vec<_>>(),
        "skip_tools": options.skip_tools,
    });
    crate::server_link::with_chain(request, options)
}

#[cfg(test)]
mod server_request_tests {
    use super::*;

    #[test]
    fn a_rack_the_server_would_refuse_is_refused_before_the_job_is_planned() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("I8d.ncd"));
        // a place for the tool in the chuck without saying that it comes holding one
        app.job_options.rack_carry_slot = Some(3);
        app.start();
        assert_eq!(
            app.error.as_deref(),
            Some("bad_rack: rack.carry_slot needs rack.carry_in")
        );
        assert!(app.run.is_none());
        app.job_options.rack_carry_slot = None;
        app.job_options.rack_first = 15;
        app.start();
        assert_eq!(
            app.error.as_deref(),
            Some("bad_rack: rack.first may be up to 14 places")
        );
        assert!(app.run.is_none());
        // a job with nothing wrong in its rack starts as it always did
        app.job_options = crate::job::JobOptions::default();
        app.start();
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.run.is_some());
    }

    #[test]
    fn the_job_sent_to_the_server_carries_the_tools_that_are_switched_off() {
        let tools = [JobTool {
            number: 1,
            extra_stroke_mm: 0.0,
            feed_mm_min: 1000,
            spindle_rpm: 24000,
        }];
        let holes = [JobHole {
            tool: 1,
            x_mm: 5.0,
            y_mm: 6.0,
        }];
        let skipping = crate::job::JobOptions {
            skip_tools: vec![2, 3],
            ..Default::default()
        };
        let r = server_drill_request("a.ncd", 1.6, &tools, &holes, &skipping);
        assert_eq!(r["kind"], "drill");
        assert_eq!(r["skip_tools"], serde_json::json!([2, 3]));
        assert_eq!(r["holes"].as_array().unwrap().len(), 1);
        assert_eq!(r["tools"][0]["spindle_rpm"], 24000);
        let none = server_drill_request("a.ncd", 1.6, &tools, &holes, &Default::default());
        assert_eq!(none["skip_tools"], serde_json::json!([]));
        // without chaining the request is the one of the first version
        assert!(none.get("rack").is_none() && none.get("request_version").is_none());
        assert!(r.get("rack").is_none());
    }

    #[test]
    fn a_job_chained_on_the_tool_changer_tells_the_server_so() {
        let tools = [JobTool {
            number: 1,
            extra_stroke_mm: 0.0,
            feed_mm_min: 1000,
            spindle_rpm: 24000,
        }];
        let holes = [JobHole {
            tool: 1,
            x_mm: 5.0,
            y_mm: 6.0,
        }];
        let chained = crate::job::JobOptions {
            rack_first: 0,
            rack_carry_in: false,
            rack_carry_out: true,
            ..Default::default()
        };
        let r = server_drill_request("a.ncd", 1.6, &tools, &holes, &chained);
        assert_eq!(r["request_version"], 2);
        assert_eq!(r["rack"]["carry_out"], true);
        assert_eq!(r["rack"]["carry_in"], false);
        assert_eq!(r["rack"]["first"], 0);
        // everything else of the request is as without chaining
        let plain = crate::server_link::without_chain(&r).unwrap();
        assert_eq!(
            plain,
            server_drill_request("a.ncd", 1.6, &tools, &holes, &Default::default())
        );
    }
}

#[cfg(test)]
mod reader_limit_tests {
    use super::*;

    #[test]
    fn a_big_drill_file_is_read_and_the_screen_says_it_is_big() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let dir = std::env::temp_dir().join(format!("drillpro-big-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("big.ncd");
        // a little more than the warning limit of the bytes (16 MiB) and far under the hard limits
        let mut text = String::from("%\nT10\n");
        text.push_str(&"X1000Y1000\n".repeat(1_600_000));
        text.push_str("M30\n");
        std::fs::write(&path, text).unwrap();
        let mut app = App::new(Lang::En, &data);
        app.load_file(&path);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.loaded.is_some());
        let warning = app.warning.as_deref().unwrap_or_default();
        assert!(warning.contains("The file is big"), "{warning}");
    }

    #[test]
    fn a_file_with_no_unit_in_its_header_says_the_unit_was_supposed() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let dir = std::env::temp_dir().join(format!("drillpro_units_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bare = dir.join("bare.ncd");
        std::fs::write(
            &bare,
            r#"%
T01
X1000Y1000
X2000Y1000
M30
"#,
        )
        .unwrap();
        let said = dir.join("said.ncd");
        std::fs::write(
            &said,
            r#"M48
INCH
%
T01
X1000Y1000
X2000Y1000
M30
"#,
        )
        .unwrap();
        let mut app = App::new(Lang::En, &data);
        app.set_drill_format(None);
        app.load_file(&bare);
        let refused = app.error.clone().unwrap_or_default();
        assert!(app.loaded.is_none());
        app.load_file(&said);
        let plain_inch = app.error.clone().unwrap_or_default();
        // the choice is kept in the data folder and read again by the next start
        crate::drill_format::save(&dir, Some(NumberFormat::Mils)).unwrap();
        let mut app = App::new(Lang::En, &dir);
        assert_eq!(app.drill_format(), Some(NumberFormat::Mils));
        app.load_file(&said);
        let warned = app.warning.clone().unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        for why in [&refused, &plain_inch] {
            assert!(why.contains("EH3D-FORMATS-014"), "{why}");
            assert!(why.contains("--drill-format"), "{why}");
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(warned.contains("chosen one: mils"), "{warned}");
    }

    #[test]
    fn a_refused_file_asks_for_its_format_and_nothing_is_chosen_by_itself() {
        let dir = std::env::temp_dir().join(format!("eh3d-drillpro-ask-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bare = dir.join("bare.ncd");
        std::fs::write(&bare, "%\r\nT01\r\nX1000Y2000\r\nM30\r\n").unwrap();
        let mut app = App::new(Lang::En, &dir);
        app.load_file(&bare);
        app.offer_drill_format(&bare);
        assert!(app.mode == Mode::Format);
        let mut screen = Screen::default();
        app.render(&mut screen);
        let shown = screen.to_text();
        // the first entry is no format: Enter alone keeps the file refused
        app.handle(Input::Enter);
        let after_enter = (app.loaded.is_some(), app.drill_format());
        app.load_file(&bare);
        app.offer_drill_format(&bare);
        app.handle(Input::Down);
        app.handle(Input::Enter);
        let chosen = (app.loaded.is_some(), app.drill_format());
        let kept = crate::drill_format::load(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            shown.contains("Number format of this drill file"),
            "{shown}"
        );
        assert!(shown.contains("metric-3.3-lz"), "{shown}");
        assert_eq!(after_enter, (false, None));
        assert_eq!(chosen, (true, Some(NumberFormat::Mils)));
        assert_eq!(kept, Ok(Some(NumberFormat::Mils)));
    }

    #[test]
    fn a_file_that_is_not_there_is_an_error_and_the_file_already_loaded_stays() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("I8d.ncd"));
        assert!(app.error.is_none() && app.loaded.is_some());
        let before = app.loaded.as_ref().map(|l| l.path.clone());
        app.load_file(&data.join("there-is-no-such-file.ncd"));
        assert!(app.error.is_some(), "an error must be shown");
        assert_eq!(app.loaded.as_ref().map(|l| l.path.clone()), before);
        // a folder where a file is expected is an error too, not a panic
        app.error = None;
        app.load_file(&data);
        assert!(app.error.is_some());
    }

    #[test]
    fn a_file_of_nothing_but_comments_and_blank_lines_does_not_panic() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let dir = std::env::temp_dir().join(format!("drillpro-empty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in [
            ("empty.ncd", ""),
            ("blank.ncd", "\n\n  \n"),
            ("comment.ncd", ";\n(note)\n%\n"),
        ] {
            let path = dir.join(name);
            std::fs::write(&path, text).unwrap();
            let mut app = App::new(Lang::En, &data);
            app.load_file(&path);
            // either it is taken with no holes or it is turned down with a reason: never both, never nothing
            let holes = app.loaded.as_ref().map(|l| l.file.holes.len());
            assert!(
                app.error.is_some() || holes == Some(0),
                "{name}: error {:?}, holes {holes:?}",
                app.error
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_with_a_hole_drilled_twice_says_how_many_and_the_plan_can_skip_them() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let dir = std::env::temp_dir().join(format!("drillpro_repeats_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let twice = dir.join("twice.ncd");
        std::fs::write(
            &twice,
            "%\nT01\nX1000Y1000\nX2000Y1000\nX1000Y1000\nT02\nX1000Y1000\nM30\n",
        )
        .unwrap();
        let once = dir.join("once.ncd");
        std::fs::write(&once, "%\nT01\nX1000Y1000\nX2000Y1000\nM30\n").unwrap();
        let mut app = App::new(Lang::En, &data);
        app.load_file(&twice);
        let said = app.warning.clone().unwrap_or_default();
        let wanted = format!("{}: 1", tr(Lang::En, Text::DuplicateHoles));
        assert!(said.contains(&wanted), "{said}");
        // as the file says: all four holes are in the plan, and no line about repeats
        let (lines, fits) = app.plan_report_with(true).unwrap();
        assert!(fits);
        assert!(lines.contains(&"holes: 4".to_string()), "{lines:?}");
        assert!(!lines.iter().any(|l| l.starts_with("repeats left out")));
        assert!(
            lines.iter().any(|l| l.starts_with("tool 1: 3 holes, ")),
            "{lines:?}"
        );
        assert_eq!(
            app.plan_report().unwrap(),
            app.plan_report_with(false).unwrap().0
        );
        // with the repeats left out the job has one hole less for the tool that has one
        app.set_job_options(crate::job::JobOptions {
            skip_duplicates: true,
            ..Default::default()
        });
        let (lines, _) = app.plan_report_with(true).unwrap();
        assert!(lines.contains(&"holes: 3".to_string()), "{lines:?}");
        assert!(
            lines.contains(&"repeats left out: 1".to_string()),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("tool 1: 2 holes, 25.4 mm of travel")),
            "{lines:?}"
        );
        // a file without repeats has no warning about them, in any language
        for l in Lang::ALL {
            let mut other = App::new(l, &data);
            other.load_file(&once);
            let w = other.warning.clone().unwrap_or_default();
            assert!(!w.contains(tr(l, Text::DuplicateHoles)), "{l:?}: {w}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod running_job_tests {
    use super::*;

    /// A job for a node that accepts the link and never says a word: it stays unfinished for as long as these keys take.
    #[test]
    fn a_job_on_a_machine_cannot_be_left_or_started_again_and_esc_stops_it() {
        let node = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("I8d.ncd"));
        let mut connection = ConnectionConfig {
            kind: ConnectionKind::Node,
            node_address: node.local_addr().unwrap().to_string(),
            ..ConnectionConfig::default()
        };
        connection.tuning.confirm_start = false;
        connection.tuning.job_log = false;
        app.set_connection(connection);
        app.start();
        assert_eq!(app.mode, Mode::Running, "{:?}", app.error);
        let job = |app: &App| {
            let run = app.run.as_ref().expect("the job is still there");
            run.real
                .as_ref()
                .map(|r| (std::ptr::from_ref(r), r.stop_asked()))
        };
        let (first, _) = job(&app).expect("a job on a machine");

        // the menu, by its letters and by the mouse
        for letter in ['v', 's', 'q', 'l'] {
            app.handle(Input::Alt(letter));
            assert_eq!(app.mode, Mode::Running, "Alt+{letter}");
        }
        for (x, _, _) in app.menu_layout() {
            app.click(x, 0);
            assert_eq!(app.mode, Mode::Running, "a click at column {x}");
        }
        app.start();
        assert_eq!(job(&app), Some((first, false)), "no second job");

        app.handle(Input::Esc);
        assert_eq!(job(&app), Some((first, true)), "Esc asks for the stop");
    }
}
