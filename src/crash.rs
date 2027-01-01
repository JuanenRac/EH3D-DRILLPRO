// =============================================================================
// EH3D-DRILLPRO - src/crash.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The program ending badly. The record of a crash: a window program on Windows has no console to show a panic, so where it happened is also appended to
//! a file next to the settings. And the signals that would end the program with a machine still moving (see [`stop_on_signals`]).

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Once, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The file of the crash records: `eh3d-crash.log` in the configuration folder of the user (`%APPDATA%\EH3D`, `~/.config/eh3d`).
pub fn log_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(|a| PathBuf::from(a).join("EH3D"))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("eh3d")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("eh3d-crash.log")
}

/// The words of a panic, whatever it was raised with.
pub fn text_of(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown".to_string()
    }
}

/// From now on a panic is also appended to the crash log (seconds since 1970, the program, its version, the words and the place) before the usual message is given.
pub fn install(program: &'static str, version: &'static str) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let path = log_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(
                file,
                "[{secs}] {program} {version}: {} at {place}",
                text_of(info.payload())
            );
        }
        previous(info);
    }));
}

/// How long a program that is told to end waits for its stops. Windows gives a closed console about five seconds.
pub const STOP_LIMIT: Duration = Duration::from_secs(4);

/// Puts the terminal back before a signal ends the program.
static RESTORE: OnceLock<fn()> = OnceLock::new();

/// From now on a signal that would end the program (a closed console, `Ctrl+Break`, `Ctrl+C` outside raw mode; `SIGINT`, `SIGTERM`, `SIGHUP`,
/// `SIGQUIT` elsewhere) first stops what runs on the machines of this computer and waits for the stops asked of the server (see
/// [`crate::runner::stop_for_exit`]). A killed process or a power cut cannot be caught. Only the first call counts; `restore` puts the terminal back.
pub fn stop_on_signals(restore: fn()) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = RESTORE.set(restore);
        signals::install();
    });
}

/// The stops, the terminal and the end of the program.
#[cfg(any(windows, unix))]
fn leave(code: i32) -> ! {
    let done = crate::runner::stop_for_exit(STOP_LIMIT);
    if let Some(restore) = RESTORE.get() {
        restore();
    }
    if !done {
        // the terminal may be gone: a failed write is no reason to panic here
        let _ = writeln!(
            std::io::stderr(),
            "STOP NOT CONFIRMED: use the physical emergency stop"
        );
    }
    std::process::exit(code)
}

#[cfg(windows)]
#[allow(unsafe_code)] // one call of the system and the function it calls back (see the SAFETY note)
mod signals {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }

    /// Runs on a thread the system makes for it. The process is ended by the system when this returns after a closed console, so the stops are
    /// done here and not left to another thread.
    unsafe extern "system" fn on_control(_event: u32) -> i32 {
        super::leave(130)
    }

    pub fn install() {
        // SAFETY: the function given lives as long as the program and has the signature the system asks for.
        unsafe {
            SetConsoleCtrlHandler(Some(on_control), 1);
        }
    }
}

#[cfg(unix)]
#[allow(unsafe_code)] // the one call of the C library; its handler only stores a number (see the SAFETY note)
mod signals {
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::time::Duration;

    static CAUGHT: AtomicI32 = AtomicI32::new(0);

    extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
    }

    extern "C" fn note(signum: i32) {
        CAUGHT.store(signum, Ordering::SeqCst);
    }

    pub fn install() {
        /// `SIG_IGN`.
        const IGNORED: usize = 1;
        // SIGHUP, SIGINT, SIGQUIT and SIGTERM: the same numbers on Linux and macOS
        for signum in [1, 2, 3, 15] {
            // SAFETY: storing an atomic is allowed in a signal handler, and the handler lives as long as the program.
            unsafe {
                if signal(signum, note as *const () as usize) == IGNORED {
                    // whoever started the program asked for it to be ignored (nohup)
                    signal(signum, IGNORED);
                }
            }
        }
        std::thread::spawn(|| loop {
            let signum = CAUGHT.load(Ordering::SeqCst);
            if signum != 0 {
                super::leave(128 + signum);
            }
            std::thread::sleep(Duration::from_millis(50));
        });
    }
}

#[cfg(not(any(windows, unix)))]
mod signals {
    pub fn install() {}
}
