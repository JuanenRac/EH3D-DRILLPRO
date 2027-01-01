<!-- =============================================================================
EH3D-DRILLPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-DRILLPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DRILLPRO
<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### A cross-platform Rust re-implementation of the drilling workflow of the classic DOS software for Bungard CCD machines, with a text-mode look-alike interface in eight languages

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust program with an 80x25 text-mode interface that reads Excellon `.NCD` drill files, the tool table and the machine configuration, orders the holes, shows them and runs the whole job either **against a simulator** (the default) or, when the machine file says so, **on a real machine** through the computer's serial port, a USB serial adapter or the EH3D-NODE-BUNGARD. 641 tests run on a computer. On one real Bungard CCD MTC the reference run of the three axes (Z, X and Y to their limit switches, with the control unit's "all three home" signal confirmed live) and the moves of every axis have been tried; **a whole drilling job has also been run on it**. The spindle, the vacuum, the tool change and the steps per millimetre (only checked against the original's configuration) are not declared as tested, nor is anything else. The screens you get by default are the classic ones of the MS-DOS program, checked cell by cell against the original; `--modern` starts the menu-driven interface instead. They work with the keyboard and the mouse, the window can be maximized (the screen scales from 640x400 up to 1080p and beyond), the configuration and tool table files are edited and saved from the dialogs, and the About button lists the Bungard CCD and CCD/2 machines (MTC and ATC supported). A console version (`drillpro-console`) draws the same screens in a terminal, with the keyboard and the mouse and no window system (SSH, a text console, an old PC). The release packages carry the basic configuration, explained line by line, and an `examples` folder from one hole to twenty thousand. The tool changer of the ATC models (automatic tool change) works from a recording of the original and has not run on a real machine.

---

> **Safety and security status:** this program is not a safety system. With a real connection (`connection` in the machine file) **Start moves the machine**: take the tool out, keep a hand on the machine's power switch and be ready to press `Esc`, which stops the job and switches the stepper drivers off (on the classic screens, while it drills, the first `Esc` pauses at the end of the hole and the second one stops). The limit switches are watched by the machine's own control unit (it stops an axis at its switch by itself); this software has no emergency stop of its own, and wrong step bytes or speeds can drive the tool into the work or the table or make the motors lose steps. The protocol layer refuses to move anything until it has been armed, and the program arms it as soon as it connects: a real connection in the machine file is the operator's statement that the machine is ready. What backs the protocol is the recording of the original program in an emulator (the golden tests); on a real machine, only the reference run, the moves of every axis and one whole drilling job are declared as tried. The project is independent: it is not made, endorsed or supported by Bungard Elektronik, and product names appear only to say which file formats and machines it is meant to work with.

## 📋 At a glance

| | |
|---|---|
| Version | `0.3.8` |
| Maturity | Scaffolding |
| Tests | 641 |
| Stack | Rust |
| On real hardware | Yes, on a Bungard CCD MTC: the reference run, the moves of every axis and a whole job. Spindle, vacuum, tool change and steps per millimetre are not declared as tested. Without a machine file it runs on the simulator |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Structure](#-repository-structure) · [Related](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Software | 🟡 | A Rust program with an 80x25 text-mode screen reads the drill file, the tool table and the machine file, orders the holes and runs the whole job against a simulator, or on a real machine when the machine file says so. |
| Tests | 🟡 | 641 tests pass (`cargo test --workspace`): the formats, the job planning, the protocol on the simulator and the screens in all eight languages. |
| File readers | 🟡 | The `.NCD` drill file, the tool table `DRILLPRO.DTD` and the machine file `DRILLPRO.DCF` are read; only with small sample files written for the tests, not with files from real boards. |
| Machine protocol | 🟠 | The byte protocol of the control unit was rebuilt by reverse engineering and `docs/PROTOCOL.md` still lists parts that are hypotheses; the protocol layer refuses to move anything until it has been armed. |
| Interface | 🟡 | The text-mode screen, the menus, the file dialog and the vector view of the holes speak all eight languages (tested); Chinese and Japanese need a CJK font in the system. |
| Real hardware | 🟠 | On one Bungard CCD MTC the reference run of the three axes, the moves of every axis and a whole drilling job have been run. The spindle, the vacuum, the tool change, the steps per millimetre (only checked against the original's configuration) and anything else are not declared as tested. |
| Safety in use | 🟡 | `Esc` (twice on the classic screens while drilling) stops a plunge or a spindle start within a fraction of a second and a long X/Y move in about a second, and switches the stepper drivers off, and the machine's own control unit watches the limit switches; the software has no emergency stop of its own. |
| Server connection | 🟠 | With `connection = server` the program sends the job to EH3D-SERVER and follows its progress; this path has only been exercised against the simulator. |
| Ready-made packages | 🟡 | The first release carries packages for Windows, Linux and macOS (Apple silicon and Intel), each with its SHA-256, built by the release workflow. |
| Documentation | 🟡 | README in eight languages, the protocol notes with what is still a hypothesis, and the guide to the machine file with every tuning value. |

## 🎯 Overview

* The **file readers**: Excellon `.NCD` drill files (with or without the `M48` header, modal coordinates, imperial units of 1 mil), the tool table `DRILLPRO.DTD` and the machine configuration `DRILLPRO.DCF`.
* The **job planner**: orders the holes (as in the file, X first, Y first or shortest path) and keeps them grouped by tool.
* The **interface**: an 80x25 text-mode screen with CGA colours, menus, a file dialog and a vector view of the holes, shown in a window. It speaks English, Spanish, Italian, German, French, Portuguese, Chinese and Japanese: choose the language from the menu or start with `--lang`.
* The **machine protocol** (`protocol/`, crate `eh3d-drillpro-protocol`): a library with no interface: byte transport (serial port or simulator), motion planning in millimetres with acceleration ramps, and a safety gate that refuses motion until it is armed.
* The **simulator**: the whole job runs to the end without hardware; the tests use it.
* The **machines**: those with a serial-port control unit that ran the DOS software 4.6: Bungard CCD MTC and CCD/2 MTC (manual tool change; the CCD/2 has the smaller table of 325 x 270 mm). The table size and the other machine constants come from the machine's configuration file. It has been tried on a CCD MTC only, and the spindle and vacuum cleaner outputs have not been tried yet. The two ATC models (CCD ATC and CCD/2 ATC, automatic tool change) are covered too, through the rack of the tool changer in the machine file; the changes of tool follow a recording of the original and have not run on a real machine. The XL models and the machines made since have a modern control unit and software of their own and are not covered.
* The **machine file** (`machine.cfg`, shared by DRILLPRO and ROUTEPRO): how the job reaches the machine (`demo` simulator, `rs232` the computer's own serial port, `usb` a USB serial adapter or `node` the EH3D-NODE-BUNGARD over the network) and, one value per line, everything tuned on a real machine: search speeds and ramps, the calibration jump, the limits of the motors. Two of its values: `server_max_answer_mib` (8 by default, 1 to 256) is the most the program reads from one answer of the server, and `level_max_lift_mm` (2 by default, 0.1 to 20) is the most the correction of a height map may lift or lower Z at any point of a route; a map that asks for more is refused. Jobs run directly on a machine from this computer are written to `eh3d-jobs.log` of the data folder, at the start and at the end (`job_log`, on by default).
* A job can be paused: it holds at the end of the hole or path it is on, with the head clear of the board (`P` on the menu screens, `Esc` on the classic ones, where `Cont.` goes on); `pause_spindle = stop` also stops the spindle and asks again before the head moves. A job on EH3D-SERVER cannot be paused from here, and stopping works at any moment as before.
* The **reference run**: Z up to its limit switch, then X and Y, then a smooth calibration jump. The control unit reports "all three axes home" on the RI line, which the program watches; when the machine is parked it skips the searches, moves X and Y 10 mm away from their switches and searches for them again, so it sees them arrive live.
* **Steady motion**: moves go out as one continuous stream whose byte positions carry the time (a USB adapter delivers bytes in bursts otherwise), Z moves byte by byte, and a stop cancels the job and switches the stepper drivers off: a move of Z or a spindle start is cut part way, within a fraction of a second, and an X/Y move sent as one stream ends the piece already sent first (about a second).
* **A plan on paper, with no machine** (`drillpro-plan FILE.NCD [--data DIR] [--lang CODE]`): works out what a job would do with the same holes, tools, rack and machine file that a start uses, and prints the holes, the tools, the steps of the plan, the holes left out, how far each axis goes, the time, the checks of the work and the verdict against the course. Nothing is connected or sent. The plans of the sample files are stored in `tests/golden/` and compared by a test, so a change that moves a step, a time or a check shows up.
* **The options of the form in the plan on paper, and the holes drilled twice:** `drillpro-plan` also takes `--sort none|x|y|special`, `--from N` and `--to N` (the vectors of the file, counted from 1), `--skip-tool T` (any number of times), `--skip-duplicates`, `--per-tool` (a line for each tool with its holes and the travel of the drill) and `--check` (the exit code is 1 when the plan leaves the course of the machine). A file that drills a hole twice (the same tool at the same place) says how many when it is loaded; `--skip-duplicates` (the job option `skip_duplicates`, off by default) leaves the repeats out and the plan counts them (`repeats left out`).
* **The project of the suite (`.eh3d`)** (`src/eh3dfile.rs`): `drillpro-plan project info FILE.eh3d` shows the layers of the job (the branch `manufacturing/`, a `.eh3dproj` package) and the plans kept in the project, and ends with the code 1 when they are out of date; `drillpro-plan project plan FILE.eh3d [--layer NAME]` plans each drill layer of the job (or the one named) and keeps each plan in the branch `drillpro/` only, with a copy of the layer and the content of the branch it came from. The window and the terminal version open a `.eh3d` file and, when its job has more than one drill layer, ask which one to open instead of taking the first (`--layer NAME` answers it from the command line, also for a ZIP archive with several drill files); the screen says which layer of how many is open and which ones are not drilled with it, also when a job ends on a real machine, says when the plans are out of date, and `Ctrl+S` keeps the plan of that layer. No file for the machine is made. Tested with invented files, without a screen; no person has tried it. When keeping a plan would remove a signature of the project or of its branch, the screens ask first, with `No` as the answer of `Enter`, and write nothing unless it is agreed. A project that another program saved since it was opened or kept there is not written over, also when it was saved while a question waited: the screens say so in the eight languages and offer to read it again, to keep the plan in a copy under another name or to close; `drillpro-plan project plan` refuses it too.
* **Exit codes** (`src/bin/drillpro_plan.rs`): `drillpro-plan` ends with `0` when the run went well, with `1` when a check was not passed (`--check` with a plan outside the course, the plans of a project out of date) or the work could not be done (a file that is not there or cannot be read), and with `2` when the command line was used wrongly (an option or a command that does not exist, a value that is missing or is not valid); which check failed is told in the message, not in the code. `--machines` and `--server-status` follow the same codes: `1` when the machine file cannot be read or the server does not answer, `2` when the machine file has no server to ask.
* The **spindle**: by default the control unit's own (its latch bits, up to 60000 rpm); with `spindle = node` in the machine file the job asks the EH3D-NODE-BUNGARD for it instead (a variable-frequency drive on the node's outputs, any speed up to the node's maximum, stopped on any stop). With a node the programs also read the machine's lamps, so each axis arriving at home is seen live without reading the home line in the middle of the stream.
* The **server connection** (`connection = server` in the machine file, with `server_address`, `server_token` and `server_machine`): instead of driving the machine itself, the program sends the job to the [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), which plans it with the constants of the machine, runs it through the machine's node, and tells the program how it goes; the program shows the progress and answers the dialogs as usual, `Esc` stops the job on the server, and closing the program does not stop it.
* **What the server adds to the run screen:** a job on the server shows, under the progress, the excesses of the spindle that the server cut (when the spindle switch of the machine is on `warn`; with `reject` the server refuses the job and says why) and, when the machine has the node of a drill head, the turns of the spindle and its temperature.
* The **job archives, the Offset window and the simulation**: a job can be packed in a ZIP archive (the Select File window goes inside it, and `drillpro JOB.ZIP` loads its first drilling file); the arrow next to the file name lists the patterns `*.NCD`, `*.ZIP` and `*.*`; the Load buttons of the tool and configuration windows choose the file to load; on a real machine the Offset window homes it, follows every move of the window and homes it again; and the simulated job takes the time that the machine would take.
* The **sounds**: `sound_finish` and `sound_tool_change` in the machine file are each off (the default), `default` (a tone the program makes) or the path of a WAV file of your own; the first plays when a job ends by itself, the second when the machine asks for a tool. `sound_check_ok` and `sound_check_bad` do the same for the visual check of the board with the camera of the drill head (off by default; a voice says that the check is correct or is not correct).
* **Several machines and stations**: with `connection = server`, `drillpro --machines` lists every machine of the server, grouped by station, with what each one is doing, its job and the jobs ready (the server answers for all of them at once), and `drillpro --machine ID` sends the jobs of this program to that machine instead of the one in the machine file; the machines run at the same time, one job on each.
* **The link to the server is the one of the suite:** the program talks to the EH3D server through `eh3d-serverclient` of EH3D-COMMON, the client of every machine program. Each request has a time limit and retries with growing pauses, a request that makes a job is never sent twice, and the refusals of the server are told by their code in the language of the system. The machine file takes `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default) and `server_mdns` (`off` by default) besides `server_address`, `server_token`, `server_machine` and `server_max_answer_mib`. `drillpro --server-status` asks the server how it is and prints the metrics of the link (requests, retries, latency). A server written `https://` is used only with the certificate saved in `server_tls_pin`.
* **The connection chosen in the Config window:** a drop-down with the five ways the job reaches the machine (the simulator, the serial port, a USB adapter, the EH3D node and the EH3D server) and, under it, what each one needs: a port, an address and a token, a machine of the server; what is chosen is checked, applied with OK and written into the machine file without touching its other lines.
* **A blinking cursor:** the cursor of a numeric or text field being edited blinks (half a second on, half a second off), as on the screens it follows.
* **Panels with tabs and jobs that go on:** a panel can carry tabs for the outside (how many, how wide, where) and a job can leave out the holes that are already done, so it goes on after a stop; the window opens maximized.
* **A table that is not flat, spoken notices and the node of the drill head:** the options of a job can carry the height map of the table, and every hole is drilled to the same depth into the board wherever the table is high or low (without a map nothing changes); the sound of the end of a job and of the tool request can be a voice (`sound_finish = voice:es:f`) from the folder `voices` next to the program; and the machine file can name the node of the drill head (`head_node`, `head_address`, `head_token`, `head_certificate`, `head_camera`) for the modern interface.
* **The token of the node never travels:** with `connection = node` the program answers the Challenge of the node with the HMAC proof of `node_token` and seals every later order with a key of the session and a counter, so whoever listens to the network can neither read the token nor send an order again. A node whose firmware cannot ask for the proof yet is refused unless the machine file says `node_plain_token = on` (off by default; the token then goes in the clear).
* **A summary before a start, and a dry run:** before a job moves a real machine the exact plan is followed on paper, the way the control unit reads the steps, and a window shows what the job does, how long it takes, how far each axis goes and what looks wrong in the file (a work that is tiny or far from the corner, bigger than the table, or stretched by a scale that is not 1); the job starts only when it is accepted. A plan that would take an axis past its course is refused (`dry_run = reject`, the default) or only warned about (`warn`). `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` and `sanity_far_mm` of the machine file set it. The measure and the summary come from `eh3d-summary` in EH3D-COMMON, so every program says the same.
* **Progress by time, and the time left:** the window of a run shows how much of the job is done by the time the steps take on the machine (the reference runs, the long moves and the waits weigh what they last; not everything counts as one hole) and the time left; the holes done come from marks that the plan itself carries.

### 🆚 The original and this version

The original is the closed MS-DOS program of Bungard that drives the CCD machines. This version is written again from recordings of what the original does (its screens, its files and what it sends to the control unit); no code of the original is in it. What is the same and what is different:

| Aspect | Original (MS-DOS) | This version |
|---|---|---|
| Computer | Only an MS-DOS PC (or an emulator) | Windows, Linux and macOS, 32 and 64 bits; a console version for SSH and old PCs |
| Screens | 80x25 text mode | The same classic screens by default, checked cell by cell against the original, with the mouse and a window that scales from 640x400 to 1080p and beyond; `--modern` offers a menu-driven interface and EH3D-BUNGARD-GUI a graphical one |
| Languages | The language of the program | Eight: English, Spanish, Italian, German, French, Portuguese, Chinese and Japanese, changed from the menu or with `--lang` |
| Panels | Copies of the board on the table | Copies of the board over the table; a job interrupted in the middle can go on from the next hole |
| Link to the machine | The computer's serial port to the control unit | The simulator by default; on a real machine the serial port, a USB serial adapter, the EH3D-NODE-BUNGARD over the network or the EH3D-SERVER, chosen from a drop-down in the Config window |
| Extras | None of these | A simulator that runs a whole job, sounds for the end of the job and for a tool request, several machines at once through the server, ZIP job archives, DXF and Gerber outlines, a blinking cursor, and a test suite that runs on every change |
| Source and licence | Closed, proprietary | Open source (GPL-3.0-or-later), written in Rust |
| Maturity | Years of use on real machines | Much younger: the reference run, the moves of every axis and one whole drilling job have been run on a Bungard CCD MTC; the spindle, the vacuum, the tool change and the steps per millimetre are not declared as tested |
* **Eight languages:** the text screens, menus and dialogs speak English, Spanish, Italian, German, French, Portuguese of Portugal, Chinese and Japanese, and so do the failures the program words itself (the detail given by the system or the link is shown as it comes). A settings file that names `pt-br` or `fr-ca` is read as Portuguese or French; one that names a language the program had before and has no more starts in English.

## 🧩 Role in EH3D

EH3D-DRILLPRO is a stand-alone program of the EH3D family for machines whose control unit needs the PC to generate every motor step. EH3D-ROUTEPRO, its milling sibling, reuses its protocol, screen and language support. For the jobs packed in ZIP archives it uses a crate of EH3D-COMMON (`eh3d-archive`), which has to be next to it to build; the Excellon reader of EH3D-CORE-LIBS could replace its own one later. The files of the machine (the drill file, the HP-GL file, the tool tables and the machine configuration) come from the crate `eh3d-bungard-formats` of EH3D-COMMON, which has to be next to it as well.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DRILLPRO architecture: who uses it, what it holds and what it depends on" width="100%">
</p>

How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/drillpro-01-main.png" alt="Main screen of the classic program" width="80%">
</p>

<p align="center"><em>The main screen of the classic program, as the machine's own program draws it: the scale, the offset and the clip, the vectors of the job and the buttons.</em></p>

<p align="center">
  <img src="images/screens/drillpro-02-tools.png" alt="Tool data window" width="80%">
</p>

<p align="center"><em>The tool data: the extra stroke, the feed and the spindle speed of every place of the tool changer, and how much each tool has been used.</em></p>

<p align="center">
  <img src="images/screens/drillpro-03-config.png" alt="Parameters window of the machine" width="80%">
</p>

<p align="center"><em>The parameters of the machine: the coordinates of the files, the sorting of the holes, the speeds, the ramps, the correction and the language.</em></p>

<p align="center">
  <img src="images/screens/drillpro-04-connection.png" alt="Connection with the machine, with the list of the ways to reach it" width="80%">
</p>

<p align="center"><em>The connection with the machine: the way chosen in the drop-down and what it needs (here the EH3D server).</em></p>

## 🚀 Quick start

You need a stable Rust toolchain.

```bash
cargo build --release --features gui
cargo test --workspace --features gui,console
cargo clippy --workspace --all-targets --features gui,console -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Run it with `run.bat` (Windows) or `./run.sh` (Linux and macOS); both build the program first if needed: `run.bat [FILE.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` is the folder with `DRILLPRO.DTD` and `DRILLPRO.DCF` (default: `run-data/`, a copy of `config/` made the first time) and `--dump` prints the screen as plain text. Keys: `Alt` plus the highlighted letter opens a menu, arrows move, `Enter` accepts, `Esc` goes back; the menu bar can also be clicked. Chinese and Japanese need a CJK font among the system fonts. `--connection FILE` points to another machine file than the default one (`%APPDATA%\EH3D\machine.cfg` on Windows, `~/.config/eh3d/machine.cfg` elsewhere); without a machine file the program runs on the simulator. `--modern` starts the menu-driven interface instead of the classic screens. A drill file that does not declare how its numbers are written (a machine file without a header, `INCH` alone) is refused until a format is chosen: `--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz`, kept in `DRILLPRO.FMT` of the data folder (`ask` removes the choice). The screens also ask: when such a file is refused, a window offers the formats and keeps the one chosen (nothing is chosen by Enter alone), and the Parameter window (`--modern`: `F` in the configuration) changes it later.

## 🧪 Testing

The suite has 641 tests (`cargo test --workspace`). They check the file formats (the drill file, the tool table and the machine file, and writing them back), the job planning, the protocol on the simulator (bytes, motion, the reference run, the latch bits, the link to the node and the safety gate that refuses to move until armed), the classic screens cell by cell and the screens in all eight languages. The CI also runs `cargo fmt --check` and `cargo clippy` with warnings as errors, and `python -I tools/ci_validate.py` checks the manifest, the versions, the changelog and the eight READMEs. A simulation of failures (`eh3d_drillpro_protocol::faulty`) wraps the simulator and makes the link fail on purpose - a unit that does not answer, a fault line stuck high, a limit switch that never closes, a cable pulled in the middle of a run, a status that cannot be read and bytes lost with a fixed seed - and the tests check the message, the stop and the recovery. It has not run on a real machine.

Self-test for the day the program meets the machine: `python tools/machine_selftest.py` reads the machine file (`DRILLPRO.DCF`) and the tool table and checks them against the model (speeds against the serial line, acceleration, spindle start time, tool speeds, depth); `--measure` guides a stopwatch measurement and writes a proposed machine file as a new file, never over yours. It sends nothing to the machine. Its tests run in the CI (`python -I -m unittest discover -s tools -p "test_*.py"`). The steps to do by hand are in [docs/HARDWARE_CHECKLIST.md](docs/HARDWARE_CHECKLIST.md).

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). Releases are published on GitHub.

**Ready-made packages:** every release carries a package for Windows (zip), Linux (tar.gz) and macOS (Apple silicon and Intel, tar.gz) with the program, the licence and this README, each with its SHA-256 next to it. They are built by the `Release binaries` workflow of this repository. Download one from the Releases page; on Linux the window needs X11 or Wayland.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-DRILLPRO" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-DRILLPRO/
├── src/
│   ├── classic/                                 the classic screens, dialogs and keys of the MS-DOS program
│   ├── job.rs runner.rs                         ordering the holes and running the job on its own thread
│   ├── app.rs screen.rs textapp.rs              the 80x25 text-mode screen and the modern menus
│   ├── eh3dfile.rs                              the .eh3d project: job in, plans out
│   ├── i18n.rs texts.rs                         the eight languages and their texts
│   ├── gui.rs console.rs bin/                   the window, the terminal version and the executables
│   ├── server_link.rs cli.rs                    the link to EH3D-SERVER and the command line
│   ├── lib.rs                                   the root of the library
│   ├── crash.rs runlog.rs                       the record of a crash and of the jobs run
│   ├── drill_format.rs                          the format of a drill file that declares none
│   ├── input_guard.rs                           the limits on the files the programs read
│   ├── dryrun.rs summary.rs                     the dry run and the summary before a job
│   ├── hold.rs progress.rs                      the pause of a job and how far it has gone
│   └── server_wire.rs work_contract.rs          the requests to the server and their contract
├── protocol/src/
│   ├── safety.rs                                the gate that refuses to move until armed
│   ├── motion.rs positioner.rs                  motion in millimetres with ramps
│   ├── execute.rs job.rs                        turning a job into the byte stream
│   ├── homing.rs latches.rs faulty.rs           the reference run, the latch bits and the link that fails on purpose
│   ├── serial.rs node.rs nullmodem.rs           serial port, node and simulator
│   ├── connection.rs tuning.rs                  the machine file and its tuning values
│   ├── lib.rs                                   the root of the protocol crate
│   ├── link_auth.rs                             the answer to the challenge of the node
│   └── sound.rs                                 the sounds of a job: its end and a tool call
├── tests/                                       formats, job planning, the classic screens and the screens in all languages
├── docs/                                        the protocol notes, the classic screens, the connection guide and the machine file with all its values
├── testdata/                                    small sample files written for the tests
├── config/                                      the basic configuration, explained line by line
├── examples/                                    example files, from one hole to 20000
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner, the two pictures and the screenshots
├── .github/                                     CI and release workflows, issue and pull-request templates
├── build.sh build.bat                           build and test scripts
├── run.sh run.bat                               start the program
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the Rust package and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* On a Bungard CCD MTC the reference run of the three axes, the moves of every axis and one whole drilling job have been run. The spindle, the vacuum, the tool change, the steps per millimetre (only checked against the original's configuration) and anything else are not declared as tested.
* `docs/PROTOCOL.md` still lists parts of the protocol that are hypotheses; the protocol layer refuses to move anything until it has been armed.
* The file readers have only been tried with small sample files written for the tests, not with files from real boards.
* The server connection (`connection = server`) has only been exercised against the simulator.
* The tool changer of the ATC models has not run on a real machine; the XL models are not covered. Chinese and Japanese need a CJK font among the system fonts.

**Next**

* Check the steps per millimetre, the spindle, the vacuum outputs and the tool change on the machine.
* Try the file readers with files from real boards.
* Try the tool changer of the ATC models on a real machine.
* Replace its own Excellon reader with the one of [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) when that is ready.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): the milling sibling; it uses this project's protocol, screen and languages
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): the shared Excellon and G-code readers of the suite
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): the project container and the machine telemetry types of the suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): an ESP32-S3 node (Ethernet or Wi-Fi) that sits in the machine's box, sends the steps out of its own serial port with the timing a USB adapter cannot keep, reads the machine's lamps and drives the spindle's drive; it has its own web panel
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): the center of the EH3D family: it takes the jobs of this program (`connection = server`) and of the other clients, and runs them on the machine through its node

## 📚 Documentation

* [Protocol notes](docs/PROTOCOL.md): what is known about how the control unit is driven, and what is still a hypothesis.
* [Connection and tuning](docs/CONNECTION.md): the machine file, the three connections and every value ([example](docs/machine.cfg.example))
* [The classic screens](docs/CLASSIC.md): how the screens of the MS-DOS program are reproduced and checked
* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Third-party notices](docs/THIRD_PARTY_NOTICES): the crates the program is built with, their licences and their copyright notices.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.

## 🤝 Contributing & Community

* Before a pull request run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --features gui,console -- -D warnings`, `cargo test --workspace` and `python -I tools/ci_validate.py`: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Do not describe as working on a machine what has only been tried on the simulator.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
