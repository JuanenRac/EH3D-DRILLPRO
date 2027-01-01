# Changelog

All notable changes to this project are documented here.

## [Unreleased]

### Changed

- **The documents now say that a whole drilling job has been run on a Bungard CCD machine.** The spindle, the vacuum, the tool change, the steps per millimetre and anything else are not declared as tested.

### Fixed

- **A stop for a job on the server is no longer lost when the program is closed with the network down:** the program used to give up after 120 askings and closed as if the machine had stopped. It now asks for as long as it runs, and closing the window (or quitting, or Ctrl+C in the console) is held once with "STOP NOT SENT: machine may run. Use E-stop. Close again to leave" (8 languages). Asking again leaves, and the stop is then not delivered. Killing the process or a power cut still loses it. Tried against a stand-in server only.
- **A stop on a direct connection is only told as stopped when its orders left the computer:** with the cable out the run was shown as stopped although nothing had been sent. It is now a failed run that says "STOP NOT CONFIRMED: use the physical emergency stop" (8 languages), also for a head moved by hand. The control unit answers nothing to a stop, so "sent" is all that can be known. Not tried on a machine.
- **The warning of a stop that did not leave is shown whole:** it was cut at "use th" in the Offset window and in the drilling window of the modern screens. It now takes two lines, and in the Offset window it is no longer hidden behind "stopped".
- **A failure after the Offset window closed is no longer lost:** the head goes home after the window closes, and what went wrong on the way (a stop of it included) is now told in a message, or by the window that takes over the head.
- **A job the server could not start and could not cancel now counts as a stop still to be delivered,** so closing the program warns of it.
- **Leaving the program while the head moved by hand no longer drops the stop:** the program now waits for the stop to leave before it ends, on the way home too.
- **Closing the console, Ctrl+Break and the termination signals (SIGINT, SIGTERM, SIGHUP, SIGQUIT) now stop the machine before the program ends,** and wait up to 4 s for a stop already asked of the server. A job on the server with no stop asked for goes on there. A killed process or a power cut cannot be caught. Not tried on a machine.
- **An internal error while the head is moved by hand now stops the machine.**

## [0.3.8] - Stops, drill layers and certificates of the connections (not tried on a machine)

**Before updating:** read the first section; some machine files and projects are now refused until they are completed or every program that shares them is updated.

**Safety and connections:** a stop can be looked at during a cut sent as a stream, and the certificate of the server and of the node of the drill head can be held in the machine file.

**Work and screens:** the drill layer is chosen when there are several, panelization asks for the step between copies, and several windows no longer lose or invent what was typed.

The new behaviour of the connections and stops was not tried on a machine, a board or a real server.

### Before updating

- A project (`.eh3d`) or a ZIP archive with more than one drill layer no longer opens the first one by itself: the screen asks, and `drillpro-plan FILE.eh3d` needs `--layer NAME`.
- A machine file with `server_tls_pin` is also refused by older versions (an unknown setting): update the programs that share the file together.
- A machine file with `head_certificate` is refused by versions of DRILLPRO, ROUTEPRO and the modern interface older than this one (an unknown setting): update them together.
- A machine file whose head_camera is not on or off is now refused; it was read as off.

### Changed

- **In the Panelization dialog the figure written is the Step, the distance from one copy to the next.** It replaces Spacing, which was taken away from the board size. Anyone who used to write 1 for Spacing must now write the board plus the gap; the dialog proposes the board plus 1 mm. A step can go up to 999.99 mm.

### Added

- **A stop during a cut on a `usb` or `node` connection:** `stream_stop_ms` in the machine file writes a move sent as one stream in slices and looks at the cancel key before each, so that the stop does not wait for the piece to end (ROUTEPRO reads it from the same file). Off by default (0); not tried on a machine. A machine file with the setting is refused by older versions: update the programs together.
- **A step shorter than the board is warned as an overlap,** in eight languages, when there is more than one copy on that axis. It is not refused.
- **The drill layer is chosen:** when the job of a project or a ZIP archive has several, the classic and the menu screens ask which one to open, in the eight languages; `--layer NAME` answers it in `drillpro`, `drillpro-console` and `drillpro-plan`. The screen names the layer that is open and the ones left out, also when a job on a real machine ends.
- **The certificate of an HTTPS server in the machine file:** `server_tls_pin` holds the SHA-256 fingerprint of the certificate of a server written `https://` in `server_address` and is passed to the client of the server; until now such an address could not be used. A value that is not a fingerprint is refused. Not tried against a server.
- The words of the new error 18 of the node: the machine was stopped from the panel of the node.
- **The certificate of the node of the drill head in the machine file:** `head_certificate` holds the SHA-256 fingerprint of the certificate of a node written `https://` in `head_address`; a wrong value is refused, and clearing it takes the line out of the file. Not tried on a board.

### Fixed

- The tool window shows every tool of a file that uses more than fifteen, a page at a time (`PageUp` and `PageDown`), instead of only the first fifteen.
- Closing or reopening the Offset Teach window no longer cuts the way home that had just been asked for: a new hand session waits for the one before to finish before it opens the link.
- The bench tools of the protocol send nothing after a handshake that failed, the travel test keeps to the length of each axis and bounds its correction, and the node probe reads the token from EH3D_NODE_TOKEN instead of the command line.
- The Parameter window changes nothing when the connection it holds cannot be saved, and the connection window opened again keeps what had been chosen in it.
- A kept drill number format that cannot be read is said at start instead of being taken as none, and it is written through a temporary file.
- The record of a job holds the size and hash of what was loaded, also for a layer of a project, not of the file as it is on disk when the job starts.
- The files taken out of a job archive are removed when the program closes.
- The machine file is read with a byte order mark or a comment after a value, and an address taken away while another connection is chosen is emptied in the file.
- drillpro-console does --machine in the menu screens and --machines and --server-status, and refuses the picture options it cannot do; the help of drillpro-plan names the current folder as the default.
- The Italian text for no sorting was in Spanish.
- test.sh, test.bat and the documented checks build the console and the window, as the CI does.

## [0.3.7] - Say how a job ended and keep within the limits

### Before updating

- job_fault_check is on by default and reads the error line between holes. Copy machine.cfg and your DCF files before updating. Not tried on a machine.

### Before updating

- The fault line of the control unit is now read during a job (`job_fault_check`, on). Not tried on a machine: if a job that used to finish stops with a fault, set `job_fault_check = off` in the machine file and report it.
- `drillpro-plan --check` now ends with 1 when holes are left out for being outside the working area.
- `run.bat` and `run.sh` keep their machine files in `run-data/` (copied from `config/` the first time) instead of using the files of the tests.

### Fixed

- **The classic screens say how a job ended:** finished, stopped or failed with its reason, and how much of it was done. Before, the window just closed.
- **A fault of the control unit stops the job** (drivers and spindle off) instead of the steps going on being sent and counted.
- **A job sent to a server is refused when the offset or the base thickness of the machine there is not the one set here,** or when the server cannot be asked.
- A job request refused by a server for another reason than a field it does not know is no longer sent a second time.
- A drill file that cannot be read is said so also when another one was already loaded, and the first Start after it asks to look again.
- A tool missing in the tool table is shown with the values it will be drilled with, and the warning is given also without a table and in the plan. A spindle speed the control unit cannot give is said with the speed it will turn at.
- A real machine is not driven with the built-in machine configuration: a configuration file of the folder, or a saved one, is needed.
- With a height map the head rises enough before moving to a higher point; a tool rack whose approach goes past the travel is refused; the handshake of the connection waits for the control unit to answer.
- A machine file that cannot be read is no longer taken as empty (and the one replaced is kept as `.BAK`).
- The panel is forgotten when another file is loaded, is shown on the main screen, is measured with the unit and the scale of the holes and cannot ask for copies on top of each other or off the table. The clipping typed in the form no longer changes the course of the machine.
- **A held Enter or space answers once,** so it does not start or confirm a job by repeating.
- The stopwatch guide of `machine_selftest.py` proposes no acceleration when the time of the ramps is smaller than what a hand can time.
- The sample machine file of the tests is written anew.
- An outline whose sides are all too short for a tab (a round board) gets its tabs spread along the outline (shared with ROUTEPRO).

## [0.3.6] - Z steps keep their time through the node

### Before updating

- If Z moves through the network node, flash EH3D-NODE-BUNGARD 0.2.2 or later before using this version: with an older node the Z steps can reach the machine in bursts and be lost. Not tried on a machine.

### Changed

- **The shared library is pinned again:** the workflows build against EH3D-COMMON v0.5.6, and the check of the third-party notices uses the tool of the same version.

### Fixed

- **Through the EH3D-NODE-BUNGARD the Z axis moves at the planned speed:** Z goes out one byte per step, and each pause between two steps waited for the node to say something, up to 20 ms instead of about 1 ms, so a plunge was some twenty times slower than asked, the motor jerked and the tool turned standing in the material. The pause now takes what arrived without waiting and lasts the time of the step; only a move sent as a stream may end early when the node has put it out. Update the node to a version that writes single bytes as they arrive before using this: an older one puts them on the line in bursts. Checked against a stand-in node on a computer, not on a machine.
- The number of tests in the eight READMEs was behind the code; a test now counts them and fails when a document is left behind.
- **A stop is obeyed in the middle of a drill plunge and of the start of the spindle:** the cancel was only looked at between pieces of 1500 steps, more than a whole plunge, and not during the waits of the start of the spindle (up to three seconds). A move that goes out byte by byte now looks at it every tenth of a second of motion, and the waits of the spindle every 50 ms. The bytes and their timing are the same, and the braking of the spindle is not cut short. An X/Y move sent as one stream still ends the piece already handed over. Checked on the simulator, not on a machine.
- **With the menu screens (`--modern`) a job on a machine could be left without a stop in sight:** `Alt` and the menu bar changed screen while the machine drilled, and Start could open a second job. While a job on a machine has not ended the menu is not available, `Esc` stops it from its screen, and no other job is started.

## [0.3.5] - Security fix in the reading of .eh3d files

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The third-party notices list every dependency of this version again.

### Security

- **The checks and the reading of an `.eh3d` file always apply to the same content:** this version is built against EH3D-COMMON 0.5.3. Open `.eh3d` files with this version or a newer one.

### Changed

- **The shared file readers of EH3D-COMMON 0.5.3 are stricter:** drill files are read where they say (incremental coordinates, moves with the tool down and a diameter with a decimal comma were read wrongly), and what cannot be followed is refused or named. Checked with synthetic files, not on a machine.

## [0.3.4] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Fixed

- **`drillpro` and `drillpro-console` answer `--help` and refuse what they do not know (fix).** `--help` and `-h` print the usage and end with 0; an unknown option, a second file, an option without its value or a value that cannot be used ends with 2 before anything is opened. Before, the programs opened their screens and took such an argument as the name of a file or ignored it.
- **`drillpro-plan --help` and `-h` print the usage and end with 0 (fix).** They were refused as an unknown option (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Japanese says "スピンドル" for the spindle and "機械" for the machine; Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.
- **One word for one thing, as the glossary of translations of the suite says:** the question about the old offset uses the word of "Delete" in Italian and French.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.

## [0.3.3] - Safer default strokes and depths shown before moving (not tried on a machine)

### Fixed

- **Tools 01, 02 and 03 of the tool table that comes with the program drill right through:** their extra stroke was 0.0, so the tip only reached the underside of the board. It is now 0.5 mm, as for the other small drills. A table you already have is not touched: check its lines.

### Added

- **The confirmation of a real machine says the extra stroke of every tool** of the job before anything moves.

## [0.3.2] - Safe hand moves and tool places on the changer

### Fixed

- **A test of the job limits compiles again (tests only):** the number of a tool place was compared with a number of another type.
- **Keeping the old offset no longer adds it twice (safety, seen on the simulator only):** after "Delete old offset? No" the Offset Teach window showed the old offset while the machine stayed at home after its reference run, so Ok saved the offset plus the way moved by hand. The head is now taken to the position the window shows, and no move is taken until it is there.

- **A head moved by hand can be stopped (safety):** Esc (or Abort) during the reference run or a move stops it, the drivers go off and nothing queued runs; the window says so, keeps the old offset and the next press closes it. Keys pressed while the head moves are not queued any more. A window that stopped, or whose session failed, never writes the offset.

- **A busy server does not end the following of a job, nor its stop (safety):** an answer of 503, 429, 401 or 500, or no answer, to the reading of the job keeps it followed; the screen says the server does not answer. The stop is sent first; when the cancel is refused the machine itself is told to stop, and both are asked again. Once a stop was asked and the server stays silent, Esc leaves the screen and the stop is still sent. In the classic screens, Abort of a job on the server now stops it before leaving.

- **The places of the tool changer are checked for every tool:** with only some places given by hand (or only the place of the tool the chuck holds), a tool that goes to the place of its turn needs that place to be defined and within reach, so the changer is never sent to an undefined place.

- **A machine of this computer is not started without its machine file:** with no readable machine file there is no table to keep the work in, so a job on a serial, USB or node connection is refused.

## [0.3.1] - Checked arithmetic in the release build and tidier CI

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- **The machine file with all its values is linked:** `docs/machine.cfg.example` is named in the list of documents of the eight README files and in `docs/CONNECTION.md`.

- **The Repository Structure lists every source file:** the tree and the picture of the eight README files now name the files of `src/` and `protocol/src/` that were missing.

- **The head of a hand session has a ceiling in Z and a finite reach (safety, seen on the simulator only):** `TeachSession` (the Offset Teach window of this program and of EH3D-ROUTEPRO) only had a floor at home in Z, so a jog could ask the head to go as deep as a number could say; it now never goes below the depth of the machine (`z_max_depth_mm`, the same the job uses), and a number that is not finite leaves the head where it is. `TeachSession::start`, which had no limit on X and Y, now keeps the head within the travel of the largest table (`TEACH_DEFAULT_REACH_MM`, 495 by 325 mm), as `start_within` already did for the table of the machine file. The rule is one function, `runner::teach_target`, with a test of its edges and a test that a jog of a metre in every axis is cut and the session still comes home. Nothing was tried on a machine.

- The README now starts with the name and e-mail of the author.

- **The exit codes of `drillpro-plan` and of the machine-file commands follow the one convention of the suite:** 0 means done, 1 means a check was not passed or the work could not be done (a project that is out of date, `--check` far from the course, a file that cannot be read), and 2 means a wrong use (unknown option or value, a missing argument, a project name that does not exist). The former 2 for an out-of-date project and the former 3 for a check outside the course are now 1; the reason stays in the message, not in the number. `--machines` and `--server-status` end with 1 when the machine file cannot be read and with 2 when it names no server. Eight new tests cover each code, and the READMEs in the eight languages tell it.
- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`; the calls of the system that really need unsafe code carry an explicit allowance and the reason for it.

- The count of tests in the README files (all eight languages) is the one of the code, 565.

- The README files link the third-party notices, and `tests/files_roundtrip.rs` carries the author header of the other files.

## [0.3.0] - The token of the node never travels, and the README says when the machine is armed

- **The node error codes 15 EmergencyStop, 16 Locked and 17 UpdateBusy are told in words:** the link used to answer them as unknown errors; the program now says that the emergency stop of the node is pressed, that the node is locked after too many wrong tokens, or that it is installing an update. The numbers and the names are the same as in EH3D-NODE-BUNGARD (`node_error` in `protocol/src/node.rs`), checked by a unit test and by the contract test of the node.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.2.9] - The token of the node never travels, and the README says when the machine is armed

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **Addresses of the documentation range in the examples, texts and tests:** the address of a real machine is replaced by `192.0.2.10` in the settings, examples and docs, and by the private `10.20.30.40` where a test needs an address of the local network.
- **The token of the node never travels (safety):** the link to the EH3D-NODE-BUNGARD answers the Challenge of the node with the HMAC proof of the token and seals every later frame with a key of the session and a counter (HelloMac and Sealed, the same vectors as the node). A node that sends no Challenge is refused unless the machine file says `node_plain_token = on` (off by default). The three new refusals of the node are explained. 8 new tests; seen against a stand-in node only, not on the machine.
- **The README says plainly when the machine is armed:** the program arms the machine as soon as it is connected; what proves the behaviour is the recorded sessions and the golden tests, and it has not been confirmed on a real machine yet.
- **The test of local drill files no longer passes in silence:** without `EH3D_LOCAL_DATA`, or with a folder that does not exist, it says `SKIPPED` and why, and a run prints how many files it read.

## [0.2.8] - Unread or doubtful input no longer reaches the machine: layers, outlines, height maps and travel are checked

- **The test count of the documents** is brought up to date.
- **A height map that cannot level the holes refuses the job (safety):** a map with no height where the work starts or under a hole was dropped and the whole job was drilled flat without a word, and the limit `level_max_lift_mm` of the machine file was only applied to routes. Both are now refused before the job is planned, with the point, in the eight languages. 1 new test; seen on the simulator only, not on a machine.
- **EH3D-COMMON 0.4.4** is the version the workflows build with.
- **A position or a depth that is not a number, or that is far too big, no longer goes to the origin or fills the memory (safety):** a coordinate that was not a number was planned as the origin, one that was infinite or enormous made a plan of billions of steps (or overflowed the move from one end to the other) before the dry run could say the course was passed. Positions and depths are now held to 4,000,000 steps (about a hundred metres), a number that is not a number is taken to the far end, and the dry run then finds the course passed and refuses the job. Everything inside the course plans exactly as before. 2 new tests; seen on the simulator only, not on a machine.
- **A path with a point or a tab width that is not a number is left whole by the tabs of a panel,** instead of being cut into points that are not numbers. 1 new test.

## [0.2.7] - Pause holds the machine, Esc stops it and each run is recorded (not tried on a machine)

- **The machine file takes the diameter of the router's cutter:** `cutter_mm` for every tool and `cutter_mm_tN` for tool N (0 to 20 mm, off by default); ROUTEPRO uses them to offset closed paths. 1 new test.
- **A pause for the operator (safety):** a running job can be asked to hold; it does so at the end of the hole or path it is on, with the head clear of the board, never half way into a move. `P` on the menu screens (again to take it back, `Enter` to go on); on the classic screens `Esc` opens the INTERRUPTED window, where until now a real machine went on drilling while the question was on the screen: it now holds, says so, and `Cont.` goes on. `pause_spindle = stop` in the machine file (off by default) also stops the spindle, and going on starts it, waits for its speed and asks a second time before the head moves. Stopping works at any moment as before; a job on EH3D-SERVER cannot be paused from here. Tested on the simulator, not on a machine.
- **A dialog no longer loses a machine connected through a node (`connection = node`):** the node stops a session it hears nothing from for 3 s (its `idle_ms`), and the program sent nothing while it waited for a tool change, the spindle confirmation or the moves of the Offset window. It now tells the node it is still there while it waits. Found by reading both programs; not tried on a machine.
- **A record of the jobs run directly on a machine:** `eh3d-jobs.log` in the data folder gets a line when a job starts (program, connection, file name with its size and a hash, offset, thickness, holes or paths, estimated time) and one when it ends (done, cancelled or failed, the item reached, the holes or paths finished, the time and the reason). No token is written; a folder that cannot be written does not stop the job. `job_log = off` in the machine file turns it off and `job_log_max_kb` (1024) is when the file is closed and kept once. The router program and the modern interface write the same record through this library. 5 new tests; not tried on a machine.

## [0.2.6] - Drill files ask for their number format and are never read by guess (not tried on a machine)

- **The workflows take EH3D-COMMON at its tag v0.4.0** instead of a commit; no code changes.

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

- **The format window keeps the error inside its frame**, and the picture of the Parameter window in the README was taken again.

- **A refused drill file now asks for its format on the screen:** when a file does not declare how its numbers are written, a window of the classic screens and of the menu screens offers the formats with their explanation in the eight languages, keeps the one chosen in `DRILLPRO.FMT` of the data folder and reads the file with it. No format is in focus at first, so `Enter` or `Esc` alone leave the file refused. The choice can be changed later in the Parameter window (menu screens: `F` in the configuration). 3 new tests; not tried on a machine.

- **A drill file that does not declare its number format is refused until one is chosen (safety, changes what is accepted; the teach-in files written in whole mils now declare theirs):** a machine file without a header, an `INCH` or `M72` header with nothing else (read as whole mils until now, while other programs read 2.4 inches, ten times less), a unit with no digits for numbers without a point. The message says it in the eight languages. Choose once with `--drill-format mils` (the old reading), `inch-2.4-tz`, `inch-2.4-lz`, `metric-3.3-tz` or `metric-3.3-lz`: it is kept in `DRILLPRO.FMT` of the data folder, and `ask` removes it; `drillpro-plan --drill-format` applies to that run only. What a file declares always wins. To keep reading the files you read before, start once with `--drill-format mils`.

- **A confirmation names the question it answers (safety):** for a job on EH3D-SERVER, the program sends back the identifier of the question that was on the screen (`pause.question`), so a server that asks something else by then refuses the answer instead of taking it. A server of an earlier version is answered as before. Checked by the tests against a stand-in of the server.

## [0.2.5] - No program is kept over a project saved meanwhile, in the eight languages (not tried on a machine)

- **A project saved by another program is not written over:** the mark of the project is taken when it is opened, before its layers are read, and after each write; a plan is refused (`EH3D-PKG-025`), also after a question about a signature, when another program saved the file since. The screens say it in the eight languages and offer to read the project again, to keep the plan in a copy under a name that can be typed, never over a file that is there, or to close; `Enter` closes unless another choice was taken. `drillpro-plan project plan` is refused in the same way. 5 new tests.
- **Built against the tag v0.3.8 of EH3D-COMMON** (it was v0.3.3): every write of a project is checked once more just before the file is replaced.
- For a program that uses this one as a library: `eh3dfile::save_plan` is now `save_plan_since` with the mark of `mark_of`, `signature_warnings` takes that mark, `ProjectJob` holds it (`seen`), `eh3dfile::Changed` is the window of the refusal and `ClassicEngine` has four methods, with defaults, to show it.
- **The program speaks the eight languages of the project and no more:** English, Spanish, Italian, German, French, Portuguese of Portugal, Chinese and Japanese. The 29 other languages are removed, with their files in `locales/`, the tool that placed their hot keys and the Russian, Ukrainian and Greek keyboard layouts. A settings file that names `pt-br` or `fr-ca` is read as Portuguese or French (also by `--lang`); one that names another language that is gone starts in English.
- **The failures the program words itself are said in the language of the screen** (the arming, reference run, job, server and configuration file messages, and the notice of a terminal that is too small); the detail given by the system or by the link is shown as it comes, and the command line output is as before.
- For a program that uses this one as a library: `Lang` has eight values, `Lang::fallback`, `Lang::latin_key`, `CORE_LANGS` and the reading of language files are gone, and `texts::failure_text` is new.

## [0.2.4] - Safer spindle and chuck waits, emergency stop and server jobs (not tried on a machine)

- **Pauses of the spindle and of the chuck last their whole time on the node (safety):** the waits of the latch sequences are no longer ended by the node saying it has put the bytes out.
- **A stop also releases the run bit of the spindle (safety):** when the spindle was started with the output latches. Seen on the simulator only; to be confirmed on a machine.
- **A job on the server is not started after a stop** pressed, or after the program was closed, while it was still being made.

## [0.2.3] - Asks before a signature is removed and never replaces one result with another

- **The screens ask before they remove a signature:** `Ctrl+S` on a project that is signed, or whose branch `drillpro/` is, shows what would be removed and writes nothing until it is agreed (`Enter` and `Esc` leave the project as it is), in the window and in the terminal, in both looks.
- 1 new test.
- **The plan of one layer no longer takes the place of another:** two drill layers with the same name but for the extension (`board.drl` and `board.xln`) were both kept as `drill-board.txt`, so the second silently replaced the first. When two layers would share a name, each is now kept with its whole name (`drill+board.drl.txt`). A file name that two layers share is no longer chosen by guess with `--layer`: the path says which.
- **The screen says when keeping a plan removed a signature** of the project.
- 3 new tests with invented projects.

## [0.2.2] - Plans drilling from the shared project of the suite

- **The project of the suite (`.eh3d`):** `drillpro-plan project info FILE.eh3d` shows the layers of the job (the branch `manufacturing/`, a `.eh3dproj` package) and the plans kept in the project (exit 2 when they are out of date), and `drillpro-plan project plan FILE.eh3d [--layer NAME]` plans each drill layer of the job and keeps the plans in the branch `drillpro/` only, with a copy of each layer and a reference to the content of the job. The screens (window and terminal, classic and menus) open a `.eh3d` file with the first drill layer of its job and `Ctrl+S` keeps its plan; the file list offers `*.EH3D`.
- The crate `eh3d-project` of EH3D-COMMON is now used.
- **Behaviour tests at the exact edge, and the keys of the Greek layout fixed:** `protocol/tests/behaviour.rs` and `tests/behaviour.rs` add 58 deterministic tests: the bytes, the number of steps and the ramp of a move (the simulator ends where the plan says), the rounding of the original, the geometry and its speeds, the levels of Z, the paced stream, the limits of the files that are read (at the byte, the line and the digit), the codes and the order of the languages, the width and the hot keys of the typed letters, the choice of a text and the progress of a plan with its time left. They found a misplaced letter in the Greek keyboard layout: the keys from S to M of a Greek keyboard did not reach their hot letters (a stray sigma shifted every pair after A); the layout is now the standard one.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`DRPR-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.
- **Built against the released shared library:** the workflows take the tag v0.3.3 of EH3D-COMMON instead of its main branch.

## [0.2.1] - Pictures of the window renewed and the server link tests of the shared client

- **The pictures of the README are new:** they were written again by the picture mode (`--shot`) of the published program.
- **The link to the server is the client of the suite:** the requests to the EH3D server go through `eh3d-serverclient` of EH3D-COMMON instead of a reader of the program's own: each request has a time limit and retries with growing pauses, a request that makes a job is never sent twice (a time-out on the start of a job is an error, not a second job), the state of the link and its metrics are kept, and a refusal of the server is still an answer with its status and code, so the callers read it as before. The size limit of an answer, the check of the address, the token and the path, and the warning for a token that would travel in the clear are the ones of the client.
- **The machine file takes the limits of the link:** `server_timeout_s` (1 to 120 seconds, 15 by default), `server_retries` (0 to 5, 2 by default) and `server_mdns` (`on` or `off`, `off` by default) are read with their ranges, a value out of its range is an error that says its line, and the example of the machine file carries them. The Connection window leaves them as the file has them.
- **The refusals and the failures of the network are told by their code in the language of the system:** a job that the server refuses, a login that is not valid or a server that cannot be reached is explained with the text of the catalog of the server in English, Spanish, Italian, German, French, Portuguese, Chinese or Japanese (taken from `LC_ALL`, `LC_MESSAGES` or `LANG`; English for any other), followed by the detail the server gave when the text does not hold it.
- **`drillpro --server-status`:** asks the server how it is (its name, version, state and API revision) and prints the metrics of the link (requests, retries, answers, losses and the latency of the answers); it leaves with 2 when the machine file has no `server_address` and with 1 when the server cannot be reached.
- **A request that cannot be written is refused before any try:** a path, an address or a token with a space, a control character or a letter that cannot be sent is an error at once, without spending the retries on it.
- **The CI and the release build take `EH3D-COMMON` at `v0.2.5`:** the sibling that is checked out is the release that has the client of the server, and the manifest asks for `min_common` 0.2.5.

## [0.2.0] - Repeated holes, plan options and a per tool report

- **A file that drills a hole twice says so when it is loaded:** a hole at the same place as an earlier hole of the same tool (to the mil) is a repeat, and the warning under the job tells how many (`job::duplicate_holes`), in the eight languages of the program; the files of `locales/` carry the text in their languages. Nothing is left out unless asked. Tested with repeats of one tool, the same place for another tool, a hole one mil away and a file without repeats in every language.
- **Holes drilled twice can be left out of a job:** the job option `skip_duplicates` (off by default, so every hole of the file is drilled as the file says) leaves a hole that repeats the place of an earlier hole of the same tool out of the selection, after the vectors asked for are taken and before the holes are ordered; `Selection::duplicates` counts them and the plan prints `repeats left out` when there are some (`job::without_duplicates`). Tested through the selection, with a vector range, and through the plan.
- **The plan on paper takes the options of the form:** `drillpro-plan` accepts `--sort none|x|y|special` (`Sorting::parse` and `Sorting::name`, read back by name), `--from N` and `--to N`, `--skip-tool T` (more than once) and `--skip-duplicates`, so a plan can be made for the same part of the job a start would do; a value that is not a whole number or a sorting that does not exist is refused naming the option. Without options the lines are the stored ones. `App::set_sorting` and `App::set_job_options` do the same for a program that uses the library.
- **A line for each tool in the plan:** `--per-tool` adds `tool N: H holes, T mm of travel` for every tool of the plan (`job::tool_lines`, the travel is the one of the drill between its holes, in the order of the job), through `App::plan_report_with`; `plan_report` keeps its lines. Tested with a travel worked out by hand, a tool that comes back later and the command line.
- **The plan can end with a code that says whether it fits the machine:** `drillpro-plan --check` exits with 3 when the exact plan leaves the course of the machine file and with 0 when it stays inside; `App::plan_report_with` gives the same verdict as its second value. The exit code 3 is only tested for the way it is produced, with no sample file that leaves the course.

## [0.1.9] - Limits for the correction of a height map and the server answer, a unit warning and a stop heard during searches

- **The machine file has a limit for the correction of a height map:** `level_max_lift_mm` (2 mm by default, 0.1 to 20) is the most the correction may lift or lower Z at any point of a route; the router program reads it from the same file. Tested with the default, the limits and the text of the refusal.

- **A file that does not say its unit is said to be read as mils:** when a drill file has no `METRIC`, `INCH`, `M71` or `M72`, the warning under the job tells that its numbers are read as thousandths of an inch (a file in inches written without a header would otherwise come out ten times larger), in the 37 languages, and the warning `units_supposed` of the server is read and shown the same way. Tested with a file with no unit and one with `INCH`, and with the reading of the code of the server in every language.

- **The limit on the server answer is no longer a field of `Client`:** the setting `server_max_answer_mib` is kept by the program (set from the machine file by `Client::new`, or with `set_max_answer_mib`), so that a `Client` written out field by field keeps compiling. This replaces the previous entry about the limit as a field.

- **The most the program reads from the server is a setting of the machine file:** `server_max_answer_mib` (8 by default, from 1 to 256; another value is refused naming its line) replaces the fixed limit on the answer of the server, and `docs/machine.cfg.example` lists it. Tested with the key in the file, values out of range and a server answer between the default and a wider limit.

- **The machine file is written whole and private, and the answer of the server is bounded:** saving the connection writes a temporary file (readable by the user only on Unix, as the file holds the token) and renames it over the machine file, so that a failed write leaves the old one; the answer of the server is read up to 8 MiB and a longer one is refused. Tested with a folder in place of the file, the files left in the folder, the mode on Unix and a server that sends 9 MiB.

- **`TeachSession::start` keeps its signature:** the limit of X and Y of the Offset jog is taken by the new `TeachSession::start_within(config, job_machine, reach_mm)`; `start` is the same call with no limit of its own, so a program that builds on the library keeps compiling.

- **The Offset jog stays on the table and a closed window stops at once:** the jog of the Offset window limited Z but added X and Y without limit, so the head could be sent past the table or against the home switches with negative values. X and Y are now cut to 0..the clip of the machine both in the window and, as a second guard, in the session that moves the machine. A session that is dropped no longer runs the jogs still waiting in its queue: the cancel flag is read before each jog and the machine is stopped. Tests cover the window clamp and a session with a short reach.

- **A stop is noticed during the searches towards the switches, the seeks and the move away from them:** these moves used to be sent as one stream and waited for to the end (about ten seconds on X with the default settings) without asking the cancel hook again. They are now cut into pieces of `cancel_piece_steps`, the hook is asked before each piece and the machine is stopped at once. With the default settings the home line is still read once, after the last piece (the earlier pieces go out ahead, so the line does not run dry); with a watch chunk or one byte at a time every piece is watched on its own. Tests cancel in the middle of a search on every connection kind, of a seek, of a watched search and of the move away.

- **A simulation of failures of the link:** `faulty::FaultyLink` wraps the simulator (or any transport) and fails on purpose: a control unit that never answers the handshake, a fault line stuck high, a limit switch that never closes, a cable pulled in the middle of a run, a status that cannot be read and bytes lost on the line, chosen by a seeded generator so the same seed loses the same bytes; `clear` plugs the cable in again. `protocol/tests/faults.rs` checks the error that is told, that nothing moves after a failed connection, that the reference run ends with no limit signal and that a second run works after the recovery. It has not run on a real machine.

## [0.1.8] - Warning when the token would travel in the clear

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and what the repository checks besides it is in jobs of their own, with the check of the CHANGELOG.
- **A warning when the token would travel in the clear:** the window of the connection shows, in two red lines in the 37 languages, that the connection is not encrypted when the server way is chosen and its address is neither this computer nor a private network (`127.x`, `10.x`, `172.16` to `172.31`, `192.168.x`, link-local, unique-local, `.local`); an `https://` address and an empty one give none. The verdict is `server_link::plain_token_warning`, tested with the addresses of both kinds and with random text of a fixed seed.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches the READMEs, the CHANGELOG or pictures, so a change of the documentation no longer builds the code on two systems, and they keep a cache of the build. The names of the jobs are the same.
- **The CI and the release build take the sibling repositories at their released tags:** `EH3D-COMMON` at `v0.2.1`, and the other siblings at the version they were released in, instead of at `main`; the manifest asks for `min_common` 0.2.1.

## [0.1.7] - Shared job selection, typed Z direction, reader limits and warnings of the server

- **A pull request must say what it changes:** the validation runs `tools/changelog_pr_check.py` on a pull request (it fails when the CHANGELOG has no new line under [Unreleased]; the label `no-changelog` skips it), the same check as the other repositories of the suite.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.
- **The CI keeps its actions up to date and does not pile up runs:** a `dependabot.yml` groups the updates of the GitHub Actions in one monthly request, a new push to a branch cancels the run of the older one that is still going, and the Rust jobs have a time limit, so a stuck job cannot hold a runner for hours.
- **Tests of the files that cannot be loaded:** a file that is not there or a folder is an error on the screen and the file already loaded stays; a file of nothing but comments and blank lines is either taken with no holes or turned down with a reason, never a panic.
- **The frames of the link to the node are tested against shared vectors:** `protocol/tests/frames_vectors.rs` reads `protocol/tests/testdata/frames.json`, the file the firmware of the node tests its C++ code with, and checks that `encode` writes those bytes, that the decoder reads them back one byte at a time too, and that damaged streams (a wrong CRC, a length beyond the maximum, noise or a false start before a good frame) are counted and the good frames still come out.

- **The selection of a job takes its rule from the shared crate:** `job::vector_range`, `job::panel_offsets` and `job::inside_work_area` now call `eh3d_bungard_formats::selection`, where the rule lives for every program; what is selected does not change.
- **The direction of Z has a type of its own and one table of bytes:** `bits::ZDir` (`Up`, `Down`) gives the step byte of each direction (`step_byte`) and reads it back from a byte (`of_step_byte`, which says nothing for a byte that does not step Z); the planners of the job, the homing, the movement of Z and the simulator ask it instead of repeating `Z_POS` and `Z_NEG` and the direction bit. The bytes on the line do not change. A test checks both directions and the bytes that are not steps of Z.
- **The selection of the vectors of a job is one piece of code for the drilling and the routing:** `job::vector_range` (the first and the last vector a job takes), `job::panel_offsets` (where each copy of the board goes on the panel) and `job::inside_work_area` (whether the points fall inside the working area once the offset of the machine file is added) are used by the selection of the holes here and by the selection of the paths of ROUTEPRO, so both cut the panel and the working area the same way. Three tests check the range, the grid of the panel and the edges of the working area.
- **A drill file past the limits of the readers is refused with its code, and a big one is said:** loading goes through `ncd::parse_limited` with the limits of `reader_limits.cfg` of the shared crate (bytes and lines, a hard and a warning value for each), so a file past a hard limit is refused with `EH3D-FORMATS-011` in the language of the screen and a file past a warning limit is read and the line under the file says that it is big, in the 37 languages. A test loads a drill file past the warning limit.
- **A closing or a place of the tool changer that cannot be right is turned down before the job is planned:** when a job starts, `check_rack_options` is run on the options of the job (a first place or a list of places over the limit, place 0, a tool with two places, a place given to two tools, a place for the tool in the chuck without saying it comes holding one, or a place that is also a tool's), whether the job goes to the server, to the node or to the simulation, and the screen shows the same sentence the server gives (`bad_rack: ...`). A job with a valid rack starts as it did.
- **The warnings of the server about the request are shown under the job in the language of the program:** `rack_unknown_field` (with the name of the field), `request_version_newer`, `rack_needs_v2`, `rack_no_changer` and `out_of_course` (with the axis and how far past the course) are told in up to four rows of the window of a job on the server, in the 37 languages of the shared texts (`warning_text`, `warning_lines`); a code the program does not know is not shown, and a text that comes from the server loses its control characters and is cut before it is written on the screen.
- **`out_of_course` is read from the answer of the server:** `AnswerWarning::OutOfCourse` holds the axis and the excess in thousandths of a millimetre (a missing or negative excess is 0), and the notes of the job on the server (`ServerNotes::warnings`) keep every warning of the answer.

## [0.1.6] - The contract of the job with the server, guards for the input files and the zip library at 9

- **The contract of the job request is in one place (`work_contract`):** `check_rack_options` makes the checks the server makes of a `rack` (`bad_rack`: `first` and the number of places over the limit, place 0, a tool or a place given twice, `carry_slot` without `carry_in`, at place 0 or taken) in the same order and with the same sentence, `refusal_detail` tells what the local planner refuses with the words of the server, `chain_answer` reads `rack_applied` and the warnings `rack_needs_v2`, `rack_no_changer`, `rack_unknown_field` and `request_version_newer` (a code it does not know is kept), and `unknown_rack_fields` and `chain_options` hold the request to the fields the server knows and read it back. The run window notices a rack that was not used through the same reading. With tests of every sentence and code, of the order of the checks, of the round trip of the request and, when the repository of the server is next to this one, of the sentences and codes against its documented contract.
- **The files that are read have limits (`input_guard`):** a drill file that is bigger than 64 MiB, has a character 0, a line of more than 16384 characters or a number of more than 40 digits in a row is turned down when it is loaded, with the stable code (`input_too_large`, `input_binary`, `input_line_too_long`, `input_number_too_long`) and the number of its line; files of real boards are far inside the limits and load as before. With tests of each limit, of the first problem found and of the sample files.
- Update the zip library to the version without the known vulnerabilities.
- Screenshots of the application in the README.
- **The tools of a job can be taken from the places of the rack that the person gave them:** `JobOptions` has `rack_slots` (the tool number and its place) and `rack_carry_slot` (the place of the tool the chuck comes holding), and the rack of the job carries them: every exchange of the job - taking a tool, putting the used one back, the one the chuck hands on to the next job and the last one at the end - goes to the place given to that tool, and a tool without a place is taken from the place the order of the job gives it, as before. A job with places is refused, with the number of the place, when one is not defined in the machine file or is where the machine does not reach. The request to the server carries them in `rack.slots` and `rack.carry_slot`. With tests of the order of the chuck for places that are not in the order of the job, of the chaining with places and of the checks.
- **A drilling job sent to the server carries the chaining of the tool changer:** the request has the optional `rack` field (`first`, `carry_in`, `carry_out`, with `request_version` 2) when the job is one of a chain, and is the request of before when it is not. A server that turns the field down (400 or 422) gets the job again without it, and one that does not answer `rack_applied` is noticed too: the run window says in red that the tool changes were not chained. With tests of the request with and without chaining.

## [0.1.5] - Audit fixes, the new reading limits, tests and the application icon

- **The Windows executable carries the icon of the program:** the file shows it in the explorer and the taskbar, together with the name, the description and the version, embedded by `build.rs`; other systems are not affected.
- **The window carries the icon of the program:** the title bar and the task bar show the icon of DRILLPRO.
- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Release builds are checked and attested:** `release-binaries.yml` takes the owner's go-ahead only (a manual start from main, the commit must be part of main), builds the same packages as before, writes `SHA256SUMS` and a build manifest, attests their provenance, verifies the artifact as a stranger would, prepares a draft release of unsigned files only after the owner approves it (a dry run is the default) and opens an issue `build-failed` when anything does not finish.
- **A plan on paper with no machine (`drillpro-plan`):** `drillpro-plan FILE.NCD [--data DIR] [--lang CODE]` and `App::plan_report` work out what a job would do with the holes, tools, rack and machine file that a start uses and print the facts (holes, tools, steps, holes left out) and the summary (how far each axis goes, the time, the checks of the work and the verdict against the course), in any of the languages of the program. It needs no connection and sends nothing; an option it does not know, a language it does not have or a file it cannot read is an error with exit code 1.
- **Stored plans of the sample files:** `tests/plan_golden.rs` compares the plans of `T1.NCD`, `14TOOLS.NCD` and `refholes.ncd` (English) and of `T1.NCD` in Spanish with the copies in `tests/golden/`; a change that is meant is stored again with `EH3D_UPDATE_GOLDEN=1`. It also checks that the facts do not depend on the language, that the same files give the same plan twice and the command line.

- **The README says what the ATC models do:** it no longer says that they are not supported; the tool changer follows the rack of the machine file and has not run on a real machine.
- **`job_rack` builds the rack of the tool changer from a machine file and says why a job is refused (`RackRefusal`):** more tools than places, a place with no position or a place the machine does not reach; DRILLPRO, ROUTEPRO and the modern interface use the same function, with the words in the 37 languages.
- **Where the head is during a simulated job, from the steps of the plan:** `Progress::with_track` follows the steps of the items from the switches and `ClassicEngine::head_mm` gives the head's X, Y and Z at any moment, so a view can show the trips to the tool bar and the exchanges of the tools, not only the hole that is next.
- **`JobBuilder` can change tools from a rack:** `with_rack`, `has_rack` and `chuck_swap` plan the exchange of the tool in the chuck for the next one (place 0 is the test pin), which is what a routing job needs on the machines with the tool changer.
- **More tests:** the planning of moves in steps and millimetres, the rounding of the original, the values of the machine file and their ranges, the answers of the server as they come on the wire, and the command line.
- **An answer of the server with a chunk size that is impossibly big** is refused instead of stopping the program.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, the checkouts keep no credentials, and the release workflow runs only for the owner on main, with no cache and the values of the matrix passed by environment.
- **A rack with no places** no longer stops the program when it is checked against the reach of the machine: it has no place that is outside.
- **More tests:** the gaps and the reach of the rack of the changer, the lane over the tools and the bytes of a plan.

## [0.1.4] - Shared summary, progress by time and a machine file from the start
- **The dry run and the summary before a start live in EH3D-COMMON (`eh3d-summary`):** `dryrun` and `summary` keep their paths and their functions as before, but the measure, the sanity checks, the summary and the words of them (now in `eh3d-view`, in the 37 languages) are shared with the other programs; `Summary::refusal` takes the `Limits` that `summary::limits(&tuning)` gives.

- **A folder with no machine file starts from the one that comes with the program,** so the settings (the bar of the tool changer among them) can be changed and saved there; before, every change was silently lost until a `DRILLPRO.DCF` was put in the folder. With tests.
- **The plan says where each hole ends:** `plan_drill_job_marked` gives the item that ends every hole beside the items, and `JobBuilder::mark_done` and `finish_marked` do the same for jobs that are not holes. The holes done now come from those marks, not from guessing them out of the shape of the steps.
- **Progress by time, and the time left** (`eh3d_drillpro::progress`): the share of the job done is the time of the items already done over the time of the whole plan, so a reference run no longer counts as much as one hole; the window of the run shows the percentage, a bar that follows it and the time left.
- **The errors of the link are told in words:** `ConnectError` and `HomingError` have a readable message, and the failures of a run say what was being done (connecting, the reference run, the move) instead of showing the name of the error type.
- **`test.sh` and `test.bat` run the tests of the whole workspace,** the protocol crate included.

## [0.1.3] - Summary and dry run before moving a machine

- **A dry run of the exact plan** (`eh3d_drillpro::dryrun`): the steps of a planned job are followed on paper, decoded the way the control unit reads them, to measure how far each axis goes from its switches, where the plan ends and how long the movements take; a plan that takes an axis past the course of the machine file is found before a motor turns. Shared by the programs, the interface and the server.
- **A summary before a job moves a real machine** (`eh3d_drillpro::summary`): what the job does, how long it takes, how far each axis goes and what looks wrong in the file (a work that is tiny or far from the corner of the table, bigger than the table, or stretched by a scale that is not 1), in the 37 languages. The text screens and the classic screens show it and the job starts only when it is accepted; a plan that would take an axis past its course is refused. The engines of the classic screens offer `pending_summary`, `accept_summary` and `decline_summary` to the interfaces.
- **Four new keys of the machine file:** `confirm_start` (on), `dry_run` (`reject` by default, or `warn`), `dry_run_margin_mm` (0.5), `sanity_tiny_mm` (5) and `sanity_far_mm` (150), with their lines in the example file and in `docs/CONNECTION.md`.
- **The note of BOARD THICKNESS in the sample machine file** now matches its value (1.00 is the value of the original file; 1.60 is written for a usual 1.6 mm board); before it said 1.50 was the usual one.

## [0.1.2] - A failure inside the work is told and stops the machine, a record of crashes, a self-test for the machine and a CI that builds the interface

- **A machine self-test:** `tools/machine_selftest.py` reads `DRILLPRO.DCF` and the tool table and checks them against the model of the program (speeds against the serial line, acceleration against the ramp, spindle start time, tool speeds against the spindle, depth, calibration factors) and writes `machine_selftest_drillpro_<time>.txt`. `--measure` guides a stopwatch measurement of the acceleration and the spindle start time and writes a proposed machine file as a new file, never over the machine file. It sends nothing to the machine. Its tests run in the CI.
- **`docs/HARDWARE_CHECKLIST.md`:** the steps to do by hand on the machine, with what must happen and where to write the result.
- **A failure inside the work is told, and the machine is stopped:** when the thread that runs a job (or the Offset window) panics, the run no longer stays at "running" for ever with nothing said: the machine is stopped first and the state becomes failed with "internal error" and the words of the panic.
- **A record of crashes:** a panic is also appended to `eh3d-crash.log` in the configuration folder (`%APPDATA%\EH3D`, `~/.config/eh3d`) with the program, its version, the words and the place, because a window program on Windows has no console to show it.
- **The CI builds and tests the graphical interface too** (`--features gui`, with the libraries of the window system on Linux), and checks the pictures of the README; the architecture picture pointed at files that no longer exist and now points at the ones that do.

## [0.1.1] - Cautious values named, acceleration and spindle start counted and a rack gap that stops the job

- **The tools that run with the cautious values are named:** a tool of the job that the tool table does not give (or whose line could not be read - a field missing, a letter in a number - which is then shown) is drilled with the cautious defaults as before, but the screen says which tools they are before the job goes on; the decimal comma of a Spanish or German Windows is read in the tool table.
- **The acceleration and the spindle start time of the machine file now count (not tried on a real machine):** `ACCELERATION` scales the length of the ramps - with the values that ship (10 for X and Y, 20 for Z) they are what they were, 5 makes the ramps of X and Y twice as long ("if the motors stall at the start of a move, try 5"), a higher number makes them shorter - and `SPINDLE START TIME` is the seconds to wait for each 10000 rpm for the spindle to reach its speed (0.50 gives 3 s at 60000 rpm; the 1680 ms that were fixed before are 0.28). A machine with no file keeps the fixed 1680 ms. The numbers are pinned by tests; the effect on the motors and the spindle has not been seen on a machine.
- **The request to the server cannot be split:** the names of the machine and of the jobs are written into the path as one safe segment (everything but letters, digits and `-._~` as `%XX`), and a path, an address or a token with a space, a control character or a line break is refused before it is sent. The token goes in the clear over plain HTTP: use it on a network that can be trusted or through a tunnel.
- **A gap in the rack of the tool changer stops the job:** a place with no position in the machine file is never gone to (it used to send the chuck to the origin of the table); the message gives the place.
- **The height map and the server:** a job that goes through the server is not started with a height map in use, because the server plans on a flat table; the screen says so instead of ignoring the map.
- **Slots are not lost in silence:** a drill file with slots or routed moves (`G00`/`G01`, `M15`/`M16`) is refused with the first of those lines, and a headerless body that ends in a `%` keeps its holes.
- **The connection to the node has a time limit** (three seconds for each address): a node that is off or has another address no longer leaves the window waiting for a minute or two.
- **Four new texts in the 37 languages;** `Rack::new` and `Rack::first_gap` in the protocol; tests for the tool table, the slots, the gaps of the rack and the connection.

- **The tool change of the ATC models goes over the tools:** the tool in the chuck is put back in its own place, the chuck rises over the shanks of the tools of the bar, goes to the place of the next tool, comes down, takes it and rises to home again. Each place is entered from the free side of the bar (a few millimetres along X, set in the machine file), the height of the empty chuck comes from the length of the tools and the clearance kept in the same file, and a place outside what the machine reaches stops the job with a message, as a place with no position already did. The exchange recorded on the original machines is still what a rack with no travel data plans. **The new movements have been checked on the planned steps and on the simulator only, not on a machine.**

- **Cut, copy and paste work in every field:** the window was built without the clipboard, so Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+Insert, Shift+Insert and Shift+Delete did nothing. The fields of the classic screens (drawn by the program, one line each) take a pasted text in place of the selection or at the cursor, only its first line, only the characters the field takes and no more than it can hold; Ctrl+A selects the whole field; the right button opens a menu with Cut, Copy, Paste, Select all and Undo (the entries that do not apply are greyed out, Paste also when the clipboard has no text), named in the 37 languages. 6 tests of the field.
- **Full screen:** a check box in the Parameter window and the F11 key make the window fill the screen or give it back; the choice is kept in the settings file that already holds the language (a file with only the language is read as before) and the pictures keep their size. 4 tests of the file.

## [0.1.0] - Spindle warnings of the server and the head of the drill on screen

- **What the server tells the run screen:** a job on the server shows the excesses of the spindle that the server cut (`spindle_warnings` of its view, one short text for each: the tool, the value asked for and the limit) under the progress, and, when the machine has the node of a drill head, the turns of the spindle and its temperature, asked of the server every two seconds and let go if the machine has no node or the node does not answer. The line is named in all 37 languages. 2 tests.

## [0.0.9] - No console window on Windows, hot keys in 37 languages and the tools that are off sent to the server

- **No black window on Windows:** the program no longer opens a console; started from a terminal it attaches to it, so the help and the errors are printed there as before.

- **`voice:LANG:f|m` accepts the 36 languages with a folder of voices:** the list of languages with spoken notices grows from the first eight to every language of the interface that has a code (including `pt-br`), so a folder of voices with a language added is offered in the lists of sounds. 1 test.

- **Hot keys in the 29 languages read from files:** every label that has a highlighted letter in English now has one in each of them (`~X~` in `locales/*.tsv`), written by the new `tools/make_hotkeys.py`: the first letter of the word that no other control of the same screen uses, in the alphabet of the text (Latin, Cyrillic or Greek), keeping free the six keys the teach window keeps for its arrows and not repeating a Latin and a Cyrillic letter that look alike. `--check` fails when a file would change. A variant (Brazilian Portuguese, Canadian French) keeps the letters of its main language for the words it does not change.
- **Cyrillic and Greek letters can be typed:** `Lang::hot_key` reads a typed letter in either case, ignores the Greek accent, and takes a Latin key as the letter that sits there in the standard Russian, Ukrainian or Greek layout, so both keyboards reach the same control; the keys of the arrows of the teach window follow the same places. Bulgarian and Serbian need their own Cyrillic layout. The console, the window and the menu bar use the same rule.
- **Tests on 37 languages:** the hot letters of every screen (main, parameters of both programs, tools, panels, files, quit, interrupted job and teach window) are unique in all 37 languages, every text has no mark or one pair and has it when the English one has it, the teach buttons leave the arrow keys free, and a Russian and a Greek letter work when typed. Three letters of the routing window of the Spanish, Italian and French texts that clashed with another control were changed (`Án~g~ulo cuerda` is now `Á~n~gulo cuerda`).

- **The tools that are off go to the server too:** a job sent to the EH3D server (`connection = server`) carries `skip_tools` along with the holes the program chose, so the server leaves the same tools out and never asks the operator for them (`app::server_drill_request`). 1 test.

## [0.0.8] - 37 languages and tools that can be left out of a job

- **Room for 37 languages:** `i18n::Lang` lists the eight languages of the program and 29 more (Europe and America, with Brazilian Portuguese and Canadian French as languages of their own), and the words of the new ones are read from the files of `locales/` (`Text.Name` or `CText.Name`, one line per text), with English, or the main language of a variant, for what a file does not have; the list of languages of the program scrolls. The hot-key marks `~X~` are not used in the new languages.

- **Tools switched off:** `JobOptions::skip_tools` leaves the holes of the drills that are listed out of the job (`select_holes`), so a modern interface can drill only some of the tools. 1 test.

- **Two sounds for the visual check of the board:** `sound_check_ok` and `sound_check_bad` in the machine file, with the same settings as the other two (off, `default`, `tone:N`, a WAV file or `voice:LANG:f|m`) and two new cues in the library of sounds: a short rise for a check that is correct and three low falling notes for one that is not, the sixty sounds of the catalogue for each, and the recordings `check_ok.wav` and `check_bad.wav` of the voices (a voice without them plays the beep). The program of EH3D-BUNGARD-GUI uses them.

- **Which paths are the outside of a board:** `job::outer_paths` flags the closed paths whose box does not lie inside the box of another closed path, so the tabs of a panel go only on the outside of each board and not on the pockets, slots and tracks inside it.

## [0.0.7] - Spoken notices, the node of the drill head and a table that is not flat

- **Spoken notices:** the sound of the end of the job and of the tool request can be a voice (`sound_finish = voice:es:f`, language and female or male), found in the folder `voices` next to the program (or the one the variable `EH3D_VOICES` names); a voice that is not recorded plays the tone, and the program can list the voices that are there.
- **The node of the drill head in the machine file:** `head_node` (`off`, `direct` or `server`), `head_address`, `head_token` and `head_camera` say how EH3D-NODE-BUNGARD-AUX is reached; they are written only when the node is used, and the other lines of the file stay as they are.
- **A table that is not flat:** the options of a job can carry the height map of the table, and every hole is drilled to the same depth into the board wherever the table is high or low (`plan_drill_job_levelled`); without a map nothing changes.
## [0.0.6] - The connection drop-down, a blinking cursor, tabs for panels, jobs that go on and the machines of the fleet

- **A job can go on:** the options of a job tell how many of its first holes are already done, and the job leaves them out; the desktop window opens maximized.
- **Tabs for the outside of a panel:** a panel can carry tabs (how many on each side, how wide, spread evenly, near the ends or together in the middle) and the routing of its outside is cut into the pieces between them, so the boards stay joined to the panel until they are broken out.
- **The connection chosen in the Config window:** a drop-down with the five ways the job reaches the machine (the simulator, the serial port, a USB adapter, the EH3D node, the EH3D server) and what each needs (a port, an address and a token, a machine of the server); it is checked, applied with OK and written into the machine file without touching its other lines. The same for EH3D-ROUTEPRO.
- **A blinking cursor:** the cursor of a field being edited blinks. The same for EH3D-ROUTEPRO.
- **`--keys` takes `tab` and `backtab`:** the pictures of the windows that need them.
- **The order of the holes:** the classic screens tell, through `hole_order`, the holes of the job in the order the machine drills them, so a window that draws the board marks the right ones.
- **Several machines and stations at once:** with `connection = server`, `drillpro --machines` asks the server for the whole fleet in one request and lists every machine, grouped by station, with what each one is doing, its job and the jobs ready; `--machine ID` sends the jobs to that machine instead of the one in the machine file; the client reads the answer with `eh3d-fleet` (tested on a server that answers one request, and against the real server in EH3D-SERVER).
- **The buttons answer to the pointer:** the button under the pointer lights up, and while it is pressed it sinks (it loses its shadow, goes darker and moves its letters a little); `--point COLUMN,ROW[,down]` puts the pointer there for the pictures.
## [0.0.5] - The machine files from a shared crate, sounds for the end of the job and the tool change, more patterns in the file window and screenshots

- **The classic main screen names the program that runs:** the heading under the logo says which program it is (the routing program no longer says it is the drilling one).
- **Screenshots in the README:** three pictures of the classic screens (the main screen, the tool data and the parameters) in all the eight languages of the README.
- **More patterns in the file window:** an engine can add patterns after its own (the routing program adds the drawings of a board), which the arrow next to the file name lists with `*.ZIP` and `*.*`.
- **The files of the machine come from a shared crate:** the drill file, the tool table and the machine configuration are read and written by `eh3d-bungard-formats` of EH3D-COMMON (the same code that ROUTEPRO and the modern interface use); nothing changes for the operator.
- **Sounds when the job ends and when the machine asks for a tool:** `sound_finish` and `sound_tool_change` in the machine file are each off (the default), `default` (a tone the program makes, one for each cue) or the path of a WAV file of the operator's. The sound is played by the system (PowerShell, `afplay`, `paplay`/`aplay`/`play`) in a process of its own, so it never stops a job. It is explained in the machine file and in the guide of the configuration in the eight languages.

## [0.0.4] - Jobs in ZIP archives, an Offset window that moves the machine, file patterns and a simulation at the speed of the machine

- **The simulated job follows the clock of the machine:** the engine can be advanced by seconds of machine time (`tick_for`), so a move on the simulator takes as long as it would on the machine, with the feeds and the speeds of the tools, instead of running as fast as the computer can.

- **A lighter debug build:** the `dev` profile keeps the file and line of a panic (`debug = "line-tables-only"`) but not the full debug symbols, so the `target` folder of a test run is about a tenth of its size.
- **The Offset window moves the real machine:** with a real connection (RS-232, USB-RS232 or the node) the machine homes when the Offset Teach window opens, follows every move of the window (X, Y and Z, in steps of 1, 10, 100 or 1000 mil) and goes home again with the drivers off when the window closes; the window says when it is homing and shows a failure of the link. Through the EH3D server the window does not move a machine and says so. On the simulator it only follows the position on the screen, as before.
- **The arrow of the file name opens a list of patterns:** `*.NCD`, `*.ZIP` and `*.*` (`*.DTD`, `*.DCF` and `*.*` for the tool and configuration files); the list of files follows the pattern, and job archives are listed when the pattern asks for them.

- **Buttons that did nothing now work:** Start and Panelz. without a file say "Load a file first" in a window instead of staying silent; the Load button of the Tool Data and Parameter windows opens the Select File window for the tool files (`*.DTD`) or the configuration files (`*.DCF`) of the program and loads the one chosen, saying which; the arrow at the end of the name field of Select File gives the keys to the list of files.

- **Jobs packed in ZIP archives:** the Select File window lists the `.zip` files of a folder like folders, goes inside one with Enter (or by typing its name) and shows the drilling files in it; a file is taken out into a work folder and loaded as any other. `drillpro JOB.ZIP` loads the first drilling file of the archive. The archive code is the shared `eh3d-archive` crate of EH3D-COMMON, which never lists a name that could leave the work folder.

- **A metric header is read as metric:** the `METRIC` line of the header of a drill file begins with an M and was taken for a command, so the diameters of such a file were read as inches. Now it is read as it says.

- **The build, build-test and test scripts show a live panel:** a banner with the name and version, one line per step with its time, the number of tests that passed and a summary at the end, with the whole output kept in a log file. `test.sh` and `test.bat` run only the tests and never change the version; without `tools/pretty_run.py` the scripts behave as they always did.

## [0.0.3] - The Offset teach-in, the tool changer of the ATC models, examples and a 32-bit Windows build
- **A basic configuration and examples in every release, and Windows 32 bits:** the packages now carry the machine and tool files with every line explained in plain words, a guide to them in the eight languages, the example connection file and an `examples` folder of drill files from one hole to twenty thousand; all of it is generated by scripts in `tools/` and read back by a test. The release builds also include Windows 32 bits (not tried on a 32-bit Windows).
- **The operator's dialogs in the classic screens:** the job asks, as the original does, to confirm that the spindle may start (Attention!) and, for every tool, to put it in (Tool Change: the tool, the length of the run, the spindle, the Z speed and the stroke), with Ok and Abort on the keyboard (`Enter`, `Esc`, the letters) and the mouse. The simulation stops there too, so the whole flow can be seen without a machine. Before, a job on a real machine had no way to answer these dialogs from the classic screens (the menu-driven interface did) and would wait for ever.
- **The tool changer of the ATC models (basic):** when the configuration file has the "Tool change 1=Auto" line and the rack positions, DRILLPRO changes the tools by itself: for every tool the head goes to the place of the tool that is in the chuck (place 0, the test pin, at the start), lowers Z, opens the chuck with the auxiliary output, slides to the place of the next tool, closes the chuck and goes on to the first hole; the last tool goes back to its place. The Parameter window has the **AutoChg** box of those models (`U`, or a click). A job with more tools than places in the rack is refused with a message. The sequence follows a recording of the original on an ATC model, event by event; **it has not run on a real ATC machine**, and the test pin, the drill break detector and the tool-damage check are not done yet. The manual models are not affected: the job they get is the same as before.
- **Steps on a half step:** a hole that falls exactly half way between two steps now rounds to the even step, as the original does (it showed in the recording of the changer).
- **Vacuum cleaner on the auxiliary output (optional):** `vacuum = aux` in the machine file switches the auxiliary output (latch A bit 5) on with the spindle, at its speed, and off with it. The default, `vacuum = central`, writes exactly what the original software writes on the manual machine (which never touches that bit: a relay wired to the control unit follows its spindle bits).
- **The Offset button works:** it asks "Delete old offset?" (Yes starts at home, No at the offset in the form) and opens the Offset Teach window as the original has it. The head moves in steps of 1, 10, 100 or 1000 mil (0.001 inch) with `E`/`S`/`D`/`X` (Y+, X-, X+, Y-) or the arrow keys, `R`/`C` or `PageUp`/`PageDown` for Z, `1`-`4` for the step, and the mouse on every button. The position is shown in mm and Z as the depth left. **Ok** writes the position into the Offset fields of the main screen. **Teach** starts the Teach-In mode: positions are relative to the point where it was pressed, `+ Pos` records the head position, `- Pos` takes the last one back, `Mod` puts the last one where the head is, and Ok asks "Write Teach-In file?" and writes `TEACH.NCD` (a drill file this program reads). Screens checked against the original.
- **Esc during the job asks what next:** as the original does, `Esc` while drilling or routing opens INTERRUPTED / What next? with Cont. and Abort (keys `Enter`/`C` and `Esc`/`A`, or the mouse). The job waits, with the machine still, until the operator answers; Abort stops it and brings the form back. Before the first move (homing) `Esc` still stops at once.
- **The mouse wheel** scrolls the file list (window and console).
- **The percentage** of the job window counts the holes done, as the original does.
- **Moving through the folders of the computer:** the Select File dialog lists the files, then the folders, then `..\` last, as the original does; it works from the absolute folder (a folder written as `.` could not go up before), shows the drives as `[-C-]` entries on Windows, hides dotted files, ends a long name with `~`, and tells when a folder cannot be opened. A path written in the name field (`D:\jobs\*.NCD`, `..\other`, `C:\`) goes to its folder and takes the rest as the pattern or the file; the name field takes a path of any length. The mouse wheel scrolls the list.
- **The form drives the job:** the vectors `from` and `to` choose the holes (or paths) that are done, the clip leaves out the ones that end outside the working area (counted), and the Panelization dialog's Ok repeats the job over the copies, a tool at a time so that there is one tool change; the copies are `board - spacing` apart, as the original's count works out.
- **The job window shows the job:** the position, the tool, its stroke, the speeds, the count and the drilled depth follow the planned job (the values are the planned ones, not read from the machine).
- **Enter walks the form:** accepting a field goes on to the next one, as in the original.
## [0.0.2] - The classic screens, the mouse, the real files and a console version

- **Console version:** `drillpro-console` draws the same screens in a terminal, with the keyboard and the mouse, and needs no window system: it runs over SSH, on a text console and on an old PC, in the MS-DOS spirit of the original. The terminal must be 80 columns by 25 rows or larger; a larger one shows the screen in the middle.
- **Packages:** the release carries, for Windows, Linux and macOS (Apple silicon and Intel), the program with its window and the console version, each with its SHA-256.
- **One command line:** the window and the console read the same options (`--lang`, `--data`, `--connection`, `--modern`, `--dump`).
- **Classic screens (the default):** the main form (scale, offset, clip, vectors, board, base), the Parameter, Tool Data, Select File, Panelization and Quit dialogs and the homing and job windows of the MS-DOS program, drawn cell by cell in the same layout and colours, with every text in the eight languages. `--modern` starts the menu-driven interface as before. The classic screens are a shared front end (`classic`) that DRILLPRO and ROUTEPRO both use; a test per screen compares it with screens captured from the original when `EH3D_ORIGINAL_UI` points to them, and further tests check the hot letters, the label widths and the keyboard flow in every language.
- **Chord angle:** the configuration of the routing program is read with its chord angle (`Config::route_settings`) instead of the drilling sorting.
- **Editing and the mouse:** every field takes typing, `Backspace`, `Delete`, `Home`, `End` and the arrow keys (the first key typed replaces the whole value), `Tab` and `Shift+Tab` move between fields, `Enter` accepts and `Esc` cancels. Every field, button, radio button, list entry and dialog button answers to the mouse; a double click opens a file.
- **A window that scales:** it can be maximized or resized; the screen grows from 640x400 up to any larger size (480p, 720p, 1080p and everything between) keeping its proportions, and clicks follow the scaling.
- **Real files:** the Parameter dialog edits the machine configuration and writes it back to the real file (the old one stays as `.BAK`, every comment and reserved line is kept), reloads it, and holds the language; Tool Data edits the tool table and saves it; Select File filters with patterns (`*.NCD`, `T*.PLT`, ...) and lists a folder of any size in pages; the program starts in the folder the configuration names; leaving offers to save the changed settings. Without `--data` the files are looked for in the current folder, the folder of the program and the user's configuration folder.
- **About:** the program, its version, licence and source, and the Bungard machines it knows: CCD and CCD/2 with manual tool change (MTC) supported, with automatic tool changer (ATC) not yet, tried on a CCD MTC only, and a note that the project is independent of Bungard Elektronik.
- **The layout of the README is checked in the CI:** the validator runs `tools/universal_readme_check.py` and lists, as a warning, what differs from the universal layout of the README.

## [0.0.1] - First version: file readers, job planning, text-mode interface and a simulated machine

- **Excellon reader:** `.NCD` drill files with or without the `M48` header, modal coordinates and imperial units of 1 mil, with the tool table (`.DTD`) and the machine configuration (`.DCF`).
- **Job planner:** orders the holes as in the file, X first, Y first or by shortest path, grouped by tool.
- **Interface:** an 80x25 text-mode screen with CGA colours, menus, a file dialog and a vector view of the holes, in eight languages (English, Spanish, Italian, German, French, Portuguese, Chinese, Japanese).
- **Protocol library (`eh3d-drillpro-protocol`):** byte transport (serial port or simulator), motion planning in millimetres with acceleration ramps, and a safety gate that refuses motion until it is armed with verified settings.
- **Simulator:** the whole job runs to the end without hardware.
- **Real machine:** a machine file (`machine.cfg`, shared by DRILLPRO and ROUTEPRO) chooses the simulator, the computer's serial port, a USB serial adapter or the EH3D-NODE-BUNGARD; every tuning value lives in it. `Esc` stops a drilling job and switches the drivers off, and a red banner says the machine is real.
- **Reference run:** Z, X and Y to their limit switches with the control unit's "all home" line read once the last search has gone out (reading it in the middle of the stream made the Y motor lose steps on the CH340), a short unstick move when parked, a Z search that covers the whole travel (`z_search_steps`) and a smooth calibration jump. Tried on a Bungard CCD MTC; the CCD/2 MTC is driven the same way and has not been tried. Spindle and vacuum outputs have not been tried; the two ATC models are not covered.
- **Spindle of the node:** `spindle = node` in the machine file makes the job ask the EH3D-NODE-BUNGARD for the spindle (a variable-frequency drive on the node's own outputs, any speed up to the node's maximum) instead of writing the control unit's spindle bits; the spindle is stopped on any stop. The node link also reads the machine's lamps and can ask the node to drop the rest of a search as soon as an axis is home.
- **Server connection:** `connection = server` sends the drilling job to the EH3D-SERVER, which plans it with the constants of the machine, runs it through the machine's node and tells the program how it goes; the program shows the progress, answers the dialogs and can stop the job, and closing it does not stop the job.
- **Steady motion:** moves go out as one continuous stream paced by the adapter's UART, Z moves byte by byte.
- **Documentation:** protocol notes, the connection guide with the CH340 findings, and a machine file example with every value.
- 123 tests, `cargo clippy -D warnings` and `cargo fmt --check` in CI on Linux and Windows, and a repository check of the manifest, the versions, the changelog and the eight README files.
- **Ready-made packages for Windows, Linux and macOS:** the `Release binaries` workflow builds the program with its window for Windows (zip), Linux (tar.gz; X11 and Wayland) and macOS (Apple silicon and Intel, tar.gz), each package with its SHA-256, and the release carries them.
