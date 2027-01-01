// =============================================================================
// EH3D-DRILLPRO - protocol/src/connection.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! How DRILLPRO and ROUTEPRO reach the machine, chosen in one small file the two programs share.
//!
//! ```text
//! # EH3D machine connection
//! connection = usb          # demo | rs232 | usb | node
//! rs232_port = COM1         # the computer's own serial port
//! usb_port = COM8           # a USB to RS-232 adapter
//! node_address = 192.168.0.50:5800
//! node_token = the-access-token-set-in-the-node
//! node_plain_token = off    # on only for a node whose firmware cannot prove the token yet: the token then goes in the clear
//! # Tuning of the reference run (all optional; see docs/machine.cfg.example for every value and its default):
//! sound_finish = default    # off | default | the path of a WAV file: a sound when the job ends
//! sound_tool_change = off   # the same for the sound when the machine asks for a tool
//! sound_check_ok = off      # the same for the visual check of the board (the camera of the drill head) when it is correct
//! sound_check_bad = off     # and when it is not correct
//! x_search_hz = 2700
//! xy_hz_limit = 1800      # optional: the most steps per second the X and Y motors keep up with
//! z_hz_limit = 400        # optional: the same for Z (its motor carries the spindle)
//! server_max_answer_mib = 8  # the most MiB read from one answer of the server (1 to 256)
//! server_tls_pin =          # with an https:// server_address: the SHA-256 fingerprint of the certificate of the server (several: commas)
//! server_timeout_s = 15     # how long one try of a request to the server may take (1 to 120)
//! server_retries = 2        # how many more tries after a failure of the network (0 to 5); a request that sends a job is never repeated
//! server_mdns = off         # look for the server on the local network (on | off)
//! home_signal = on          # on | off: stop the reference searches on the control unit's "all home" line (RI)
//! ```
//!
//! - `demo`: no machine; the job runs on the built-in simulator (the default when there is no file).
//! - `rs232`: the computer's own serial port, one byte at a time with the PC clock making the pauses, as the original program does.
//! - `usb`: a USB serial adapter. Its bytes come out in bursts of one USB frame, so a move is sent as one stream whose
//!   byte positions carry the time and the adapter's UART spaces them.
//! - `node`: the EH3D-NODE-BUNGARD in the machine's box, over Ethernet or Wi-Fi; the same stream, spaced by the node's UART.
//!
//! The file lives in the user's settings folder (`%APPDATA%\EH3D\machine.cfg`, or `~/.config/eh3d/machine.cfg`); a program
//! can be pointed at another with `--connection FILE`. The ports and the node are separate keys so the file can describe all
//! three and only `connection` needs changing to switch.

use std::io;
use std::path::{Path, PathBuf};

use crate::{Pacing, Simulator, Transport};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Demo,
    Rs232,
    Usb,
    Node,
    /// The EH3D server: the job is sent to it and it runs it on a machine through the machine's node.
    Server,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Demo => "demo",
            Kind::Rs232 => "rs232",
            Kind::Usb => "usb",
            Kind::Node => "node",
            Kind::Server => "server",
        }
    }
}

/// How the node of the drill head (EH3D-NODE-BUNGARD-AUX: the camera, the laser that measures the table, the speed and the temperature of the spindle) is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadNode {
    /// There is none, or the programs do not use it.
    Off,
    /// The program asks the node at its own address.
    Direct,
    /// The EH3D server relays the node of the machine.
    Server,
}

impl HeadNode {
    pub fn name(self) -> &'static str {
        match self {
            HeadNode::Off => "off",
            HeadNode::Direct => "direct",
            HeadNode::Server => "server",
        }
    }
}

/// The most MiB of an answer of the server that are read when the file does not say.
pub const DEFAULT_MAX_ANSWER_MIB: u64 = 8;
/// How long one try of a request to the server may take, in seconds, when the file does not say.
pub const DEFAULT_SERVER_TIMEOUT_S: u64 = 15;
/// How many more tries a request to the server has after a failure of the network, when the file does not say.
pub const DEFAULT_SERVER_RETRIES: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionConfig {
    pub kind: Kind,
    pub rs232_port: String,
    pub usb_port: String,
    pub node_address: String,
    pub node_token: String,
    /// Send the token of the node in the clear when the node sends no Challenge (`node_plain_token`, off by default): only for a node whose
    /// firmware is older than the proof of the token, since anybody on the network can then read the token.
    pub node_plain_token: bool,
    /// The EH3D server (`connection = server`): its address, the token of this program and the id of the machine the job is for.
    pub server_address: String,
    pub server_token: String,
    pub server_machine: String,
    /// The pinned certificates of a server whose `server_address` is `https://` (`server_tls_pin`): fingerprints or pairing codes separated by commas, as the
    /// client of the server reads them. Empty: none saved, and nothing is sent over TLS.
    pub server_tls_pin: String,
    /// The most MiB of an answer of the server that are read (`server_max_answer_mib`, 8 by default, from 1 to 256).
    pub server_max_answer_mib: u64,
    /// How long one try of a request to the server may take (`server_timeout_s`, 15 by default, from 1 to 120 seconds).
    pub server_timeout_s: u64,
    /// How many more tries a request has after a failure of the network (`server_retries`, 2 by default, from 0 to 5); a request that makes a job is never sent twice.
    pub server_retries: u32,
    /// Look for the server on the local network (`server_mdns`, off by default).
    pub server_mdns: bool,
    /// The node of the drill head (`head_node`): how it is reached, its address and token (`head_address`, `head_token`) and whether the picture of its camera is shown
    /// (`head_camera`).
    pub head_node: HeadNode,
    pub head_address: String,
    pub head_token: String,
    /// The fingerprint of the certificate of a node whose `head_address` is written `https://` (`head_certificate`, see [`head_certificate_value`]). Empty: none saved.
    pub head_certificate: String,
    pub head_camera: bool,
    /// The control unit reports "all three axes home" on RI: reference searches stop on it (see `Machine::set_home_signal`).
    pub home_signal: bool,
    /// Highest step rates (per second) the real machine's X/Y and Z motors keep up with; the speeds of the job never go above them.
    /// `None` leaves the speeds of the machine's configuration file as they are.
    pub xy_hz_limit: Option<f64>,
    pub z_hz_limit: Option<f64>,
    /// The values found by trying the real machine (search speeds, ramps, the calibration jump); see [`crate::tuning`].
    pub tuning: crate::tuning::Tuning,
    /// The sound when the job ends and the sound when the machine asks for a tool (`sound_finish`, `sound_tool_change`); see [`crate::sound`].
    pub sound_finish: crate::sound::SoundSetting,
    pub sound_tool_change: crate::sound::SoundSetting,
    /// The sounds of the visual check of the board, when it is correct and when it is not (`sound_check_ok`, `sound_check_bad`).
    pub sound_check_ok: crate::sound::SoundSetting,
    pub sound_check_bad: crate::sound::SoundSetting,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        let (rs232, usb) = if cfg!(windows) {
            ("COM1", "COM3")
        } else {
            ("/dev/ttyS0", "/dev/ttyUSB0")
        };
        Self {
            kind: Kind::Demo,
            rs232_port: rs232.into(),
            usb_port: usb.into(),
            node_address: String::new(),
            node_token: String::new(),
            node_plain_token: false,
            server_address: String::new(),
            server_token: String::new(),
            server_machine: String::new(),
            server_tls_pin: String::new(),
            server_max_answer_mib: DEFAULT_MAX_ANSWER_MIB,
            server_timeout_s: DEFAULT_SERVER_TIMEOUT_S,
            server_retries: DEFAULT_SERVER_RETRIES,
            server_mdns: false,
            head_node: HeadNode::Off,
            head_address: String::new(),
            head_token: String::new(),
            head_certificate: String::new(),
            head_camera: false,
            home_signal: true,
            xy_hz_limit: None,
            z_hz_limit: None,
            tuning: crate::tuning::Tuning::default(),
            sound_finish: crate::sound::SoundSetting::Off,
            sound_tool_change: crate::sound::SoundSetting::Off,
            sound_check_ok: crate::sound::SoundSetting::Off,
            sound_check_bad: crate::sound::SoundSetting::Off,
        }
    }
}

/// A value of `head_certificate` as it is kept: the SHA-256 fingerprint of a certificate (64 hexadecimal digits, with or without colons) as lowercase digits, a
/// pairing code (`eh3d-pin:...`) as written, or nothing. `None` for anything else.
pub fn head_certificate_value(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        return Some(String::new());
    }
    if let Some(code) = text.strip_prefix("eh3d-pin:") {
        // the key at the end is a SHA-256 in base64
        let key = code.rsplit_once(':').map_or(code, |(_, key)| key);
        return (key.len() == 44 && key.ends_with('=')).then(|| text.to_string());
    }
    let hex: String = text
        .chars()
        .filter(|c| *c != ':')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    (hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(hex)
}

/// Reads the file's text. Blank lines and lines starting with `#` or `;` are ignored; an unknown key or value is an
/// error, so a typo is never taken for a setting.
pub fn parse(text: &str) -> Result<ConnectionConfig, String> {
    let mut c = ConnectionConfig::default();
    // an editor may put a byte order mark in front of the first line
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {}: expected key = value", n + 1));
        };
        let key = key.trim().to_ascii_lowercase();
        // a comment after the value, set apart by a space; a token or a sound may hold a '#' of its own
        let value = match value.find(" #").or_else(|| value.find("\t#")) {
            Some(at) if !key.ends_with("_token") && !key.starts_with("sound_") => &value[..at],
            _ => value,
        };
        let value = value.trim().to_string();
        match key.as_str() {
            "connection" => {
                c.kind = match value.to_ascii_lowercase().as_str() {
                    "demo" => Kind::Demo,
                    "rs232" => Kind::Rs232,
                    "usb" => Kind::Usb,
                    "node" => Kind::Node,
                    "server" => Kind::Server,
                    other => {
                        return Err(format!(
                    "line {}: connection must be demo, rs232, usb, node or server, not '{other}'",
                    n + 1
                ))
                    }
                }
            }
            "rs232_port" => c.rs232_port = value,
            "usb_port" => c.usb_port = value,
            "node_address" => c.node_address = value,
            "node_token" => c.node_token = value,
            "node_plain_token" => {
                c.node_plain_token = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "yes" | "1" => true,
                    "off" | "false" | "no" | "0" => false,
                    _ => {
                        return Err(format!(
                            "line {}: node_plain_token must be on or off, not '{value}'",
                            n + 1
                        ))
                    }
                }
            }
            "server_address" => c.server_address = value,
            "server_token" => c.server_token = value,
            "server_machine" => c.server_machine = value,
            "server_tls_pin" => {
                let whole = value
                    .split(',')
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .all(|part| head_certificate_value(part).is_some());
                if !whole {
                    return Err(format!(
                        "line {}: server_tls_pin must be SHA-256 fingerprints of certificates (64 hexadecimal digits), separated by commas",
                        n + 1
                    ));
                }
                c.server_tls_pin = value;
            }
            "server_max_answer_mib" => {
                c.server_max_answer_mib = match value.parse::<u64>() {
                    Ok(v) if (1..=256).contains(&v) => v,
                    _ => {
                        return Err(format!(
                    "line {}: server_max_answer_mib must be a whole number of MiB from 1 to 256",
                    n + 1
                ))
                    }
                }
            }
            "server_timeout_s" => {
                c.server_timeout_s = match value.parse::<u64>() {
                    Ok(v) if (1..=120).contains(&v) => v,
                    _ => {
                        return Err(format!(
                            "line {}: server_timeout_s must be 1 to 120 seconds",
                            n + 1
                        ))
                    }
                }
            }
            "server_retries" => {
                c.server_retries = match value.parse::<u32>() {
                    Ok(v) if v <= 5 => v,
                    _ => {
                        return Err(format!(
                            "line {}: server_retries must be a whole number from 0 to 5",
                            n + 1
                        ))
                    }
                }
            }
            "server_mdns" => {
                c.server_mdns = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "yes" | "1" => true,
                    "off" | "false" | "no" | "0" => false,
                    _ => {
                        return Err(format!(
                            "line {}: server_mdns must be on or off, not '{value}'",
                            n + 1
                        ))
                    }
                }
            }
            "head_node" => {
                c.head_node = match value.to_ascii_lowercase().as_str() {
                    "off" => HeadNode::Off,
                    "direct" => HeadNode::Direct,
                    "server" => HeadNode::Server,
                    other => {
                        return Err(format!(
                            "line {}: head_node must be off, direct or server, not '{other}'",
                            n + 1
                        ))
                    }
                }
            }
            "head_address" => c.head_address = value,
            "head_token" => c.head_token = value,
            "head_certificate" => {
                c.head_certificate = head_certificate_value(&value).ok_or_else(|| {
                    format!(
                        "line {}: head_certificate must be the SHA-256 fingerprint of the certificate of the node (64 hexadecimal digits)",
                        n + 1
                    )
                })?
            }
            "head_camera" => {
                c.head_camera = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "yes" | "1" => true,
                    "" | "off" | "false" | "no" | "0" => false,
                    _ => {
                        return Err(format!(
                            "line {}: head_camera must be on or off, not '{value}'",
                            n + 1
                        ))
                    }
                }
            }
            "sound_finish" => c.sound_finish = crate::sound::SoundSetting::parse(&value),
            "sound_tool_change" => c.sound_tool_change = crate::sound::SoundSetting::parse(&value),
            "sound_check_ok" => c.sound_check_ok = crate::sound::SoundSetting::parse(&value),
            "sound_check_bad" => c.sound_check_bad = crate::sound::SoundSetting::parse(&value),
            "xy_hz_limit" | "z_hz_limit" => {
                let v: f64 = value.parse().map_err(|_| {
                    format!("line {}: {key} must be a number of steps per second", n + 1)
                })?;
                if !(50.0..=3840.0).contains(&v) {
                    return Err(format!("line {}: {key} must be between 50 and 3840 (the most the baud rate allows)", n + 1));
                }
                if key == "xy_hz_limit" {
                    c.xy_hz_limit = Some(v);
                } else {
                    c.z_hz_limit = Some(v);
                }
            }
            "home_signal" => {
                c.home_signal = match value.to_ascii_lowercase().as_str() {
                    "on" | "yes" | "true" | "1" => true,
                    "off" | "no" | "false" | "0" => false,
                    other => {
                        return Err(format!(
                            "line {}: home_signal must be on or off, not '{other}'",
                            n + 1
                        ))
                    }
                }
            }
            other => match c.tuning.set(other, &value) {
                Ok(true) => {}
                Ok(false) => return Err(format!("line {}: unknown setting '{other}'", n + 1)),
                Err(e) => return Err(format!("line {}: {e}", n + 1)),
            },
        }
    }
    Ok(c)
}

/// Where the shared file is looked for when no path is given.
pub fn default_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let folder = if cfg!(windows) { "EH3D" } else { "eh3d" };
    base.join(folder).join("machine.cfg")
}

/// Loads the file at `path`, or the default one. A missing default file means `demo`; a missing file that was asked
/// for by name is an error.
pub fn load(path: Option<&Path>) -> Result<ConnectionConfig, String> {
    let (file, named) = match path {
        Some(p) => (p.to_path_buf(), true),
        None => (default_path(), false),
    };
    match std::fs::read_to_string(&file) {
        Ok(text) => parse(&text).map_err(|e| format!("{}: {e}", file.display())),
        Err(e) if e.kind() == io::ErrorKind::NotFound && !named => Ok(ConnectionConfig::default()),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

impl ConnectionConfig {
    /// Short text for the screen: the kind and where it goes.
    pub fn describe(&self) -> String {
        match self.kind {
            Kind::Demo => "demo".into(),
            Kind::Rs232 => format!("rs232 {}", self.rs232_port),
            Kind::Usb => format!("usb {}", self.usb_port),
            Kind::Node => format!("node {}", self.node_address),
            Kind::Server => format!(
                "server {} machine {}",
                self.server_address, self.server_machine
            ),
        }
    }

    /// How the steps are timed with this kind of link.
    pub fn pacing(&self) -> Pacing {
        match self.kind {
            Kind::Demo | Kind::Rs232 => Pacing::Bytes,
            Kind::Usb | Kind::Node | Kind::Server if self.tuning.stream_keep_direction => {
                Pacing::StreamKeepDir
            }
            Kind::Usb | Kind::Node | Kind::Server => Pacing::Stream,
        }
    }

    /// True when the job moves a real machine.
    pub fn is_real(&self) -> bool {
        self.kind != Kind::Demo
    }

    /// Opens the link. Nothing moves yet: the handshake and the arming are the caller's (`Machine`).
    pub fn open(&self) -> io::Result<Box<dyn Transport + Send>> {
        match self.kind {
            Kind::Demo => Ok(Box::new(Simulator::default())),
            Kind::Rs232 => open_serial(&self.rs232_port),
            Kind::Usb => open_serial(&self.usb_port),
            Kind::Node => open_node(&self.node_address, &self.node_token, self.node_plain_token),
            Kind::Server => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "a job on the server runs through the server, not through a link of this program",
            )),
        }
    }
}

#[cfg(feature = "serial")]
fn open_serial(port: &str) -> io::Result<Box<dyn Transport + Send>> {
    Ok(Box::new(crate::serial::SerialTransport::open(port)?))
}

#[cfg(not(feature = "serial"))]
fn open_serial(_port: &str) -> io::Result<Box<dyn Transport + Send>> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "this build has no serial port support",
    ))
}

#[cfg(feature = "node")]
fn open_node(address: &str, token: &str, plain: bool) -> io::Result<Box<dyn Transport + Send>> {
    if address.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "node_address is not set in the connection file",
        ));
    }
    Ok(Box::new(crate::node::NodeTransport::connect_with(
        address, token, plain,
    )?))
}

#[cfg(not(feature = "node"))]
fn open_node(_address: &str, _token: &str, _plain: bool) -> io::Result<Box<dyn Transport + Send>> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "this build has no node support",
    ))
}

impl ConnectionConfig {
    /// The keys of the machine file that say how the job reaches the machine, with the value this connection has for each (what the programs write
    /// into the file when the person changes the connection). The node and the server are written only when they are used, or already have an address.
    pub fn machine_file_pairs(&self) -> Vec<(&'static str, String)> {
        let mut v = vec![
            ("connection", self.kind.name().to_string()),
            ("rs232_port", self.rs232_port.clone()),
            ("usb_port", self.usb_port.clone()),
            ("sound_finish", self.sound_finish.to_text()),
            ("sound_tool_change", self.sound_tool_change.to_text()),
            ("sound_check_ok", self.sound_check_ok.to_text()),
            ("sound_check_bad", self.sound_check_bad.to_text()),
        ];
        if matches!(self.kind, Kind::Node) || !self.node_address.is_empty() {
            v.push(("node_address", self.node_address.clone()));
            v.push(("node_token", self.node_token.clone()));
        }
        if matches!(self.kind, Kind::Server) || !self.server_address.is_empty() {
            v.push(("server_address", self.server_address.clone()));
            v.push(("server_token", self.server_token.clone()));
            v.push(("server_machine", self.server_machine.clone()));
            // a line a person wrote is kept: the programs never clear it
            if !self.server_tls_pin.is_empty() {
                v.push(("server_tls_pin", self.server_tls_pin.clone()));
            }
        }
        if self.head_node != HeadNode::Off || !self.head_address.is_empty() {
            v.push(("head_node", self.head_node.name().to_string()));
            v.push(("head_address", self.head_address.clone()));
            v.push(("head_token", self.head_token.clone()));
            // empty takes the line out of the file (see `update_machine_file`): a program that does not know the key refuses the whole file
            v.push(("head_certificate", self.head_certificate.clone()));
            v.push((
                "head_camera",
                if self.head_camera { "on" } else { "off" }.to_string(),
            ));
        }
        v
    }
}

/// The text of a machine file with the keys of `pairs` set: a line that has the key is rewritten, the other lines (the tuning of the machine, the
/// comments) are left as they are, and a key that was not there is added at the end. An empty `head_certificate` is not written, and its line is taken out.
pub fn update_machine_file(old: &str, pairs: &[(&str, String)]) -> String {
    let absent = |i: usize| pairs[i].0 == "head_certificate" && pairs[i].1.is_empty();
    let mut done = vec![false; pairs.len()];
    let mut out = Vec::new();
    for line in old.strip_prefix('\u{feff}').unwrap_or(old).lines() {
        let t = line.trim();
        let key = (!t.starts_with('#') && !t.starts_with(';'))
            .then(|| t.split_once('='))
            .flatten()
            .map(|(k, _)| k.trim().to_ascii_lowercase());
        match key.and_then(|k| pairs.iter().position(|(p, _)| *p == k)) {
            Some(i) if absent(i) => done[i] = true,
            Some(i) if !done[i] => {
                done[i] = true;
                out.push(format!("{} = {}", pairs[i].0, pairs[i].1));
            }
            Some(_) => {}
            None => out.push(line.to_string()),
        }
    }
    for (i, (k, v)) in pairs.iter().enumerate() {
        if !done[i] && !absent(i) {
            out.push(format!("{k} = {v}"));
        }
    }
    out.join("\n") + "\n"
}

/// Whether a line of the machine file sets `key`.
fn has_key(text: &str, key: &str) -> bool {
    text.trim_start_matches('\u{feff}').lines().any(|line| {
        let t = line.trim();
        !t.starts_with('#')
            && !t.starts_with(';')
            && t.split_once('=')
                .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))
    })
}

/// Writes the connection of `config` into the machine file at `path` (the default one when `None`), keeping every other line, and makes the folder.
pub fn save_connection(path: Option<&Path>, config: &ConnectionConfig) -> io::Result<()> {
    let file = path.map(Path::to_path_buf).unwrap_or_else(default_path);
    // only a file that is not there counts as empty: one that cannot be read (not UTF-8, locked) holds the tuning of the machine and is left as it is
    let old = match std::fs::read_to_string(&file) {
        Ok(old) => Some(old),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let mut pairs = config.machine_file_pairs();
    // an address that was taken away while another connection is chosen is not among the pairs: the line that is there is emptied
    for key in ["node_address", "server_address", "head_address"] {
        let written = old.as_deref().is_some_and(|text| has_key(text, key));
        if written && !pairs.iter().any(|(k, _)| *k == key) {
            pairs.push((key, String::new()));
        }
    }
    let text = update_machine_file(old.as_deref().unwrap_or_default(), &pairs);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if let Some(old) = old {
        let mut backup = file.as_os_str().to_owned();
        backup.push(".BAK");
        write_private_atomic(Path::new(&backup), old.as_bytes())?;
    }
    write_private_atomic(&file, text.as_bytes())
}

/// Writes `bytes` to a temporary file beside `file` (private to the user on Unix: the file holds the token of the server) and renames it over `file`, so that a failed write
/// leaves the old file whole. The temporary file is removed when anything fails.
fn write_private_atomic(file: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut name = file.as_os_str().to_owned();
    name.push(format!(".{}.tmp", std::process::id()));
    let tmp = std::path::PathBuf::from(name);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let written = options.open(&tmp).and_then(|mut f| {
        f.write_all(bytes)?;
        f.sync_all()
    });
    match written.and_then(|_| std::fs::rename(&tmp, file)) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[cfg(test)]
mod machine_file_tests {
    use super::*;

    #[test]
    fn the_keys_are_set_and_the_rest_of_the_file_is_kept() {
        let old = "# my machine\nconnection = demo\nx_search_hz = 2700\nusb_port = COM3\n";
        let mut c = parse(old).unwrap();
        c.kind = Kind::Usb;
        c.usb_port = "COM8".into();
        let text = update_machine_file(old, &c.machine_file_pairs());
        assert!(text.contains("# my machine") && text.contains("x_search_hz = 2700"));
        let back = parse(&text).unwrap();
        assert_eq!((back.kind, back.usb_port.as_str()), (Kind::Usb, "COM8"));
        assert_eq!(back.tuning, c.tuning);
    }

    #[test]
    fn the_node_and_the_server_are_written_only_when_they_are_used() {
        let mut c = ConnectionConfig::default();
        assert!(!update_machine_file("", &c.machine_file_pairs()).contains("node_address"));
        c.kind = Kind::Server;
        c.server_address = "10.20.30.40:18200".into();
        c.server_machine = "bench-1".into();
        let back = parse(&update_machine_file("", &c.machine_file_pairs())).unwrap();
        assert_eq!(
            (back.kind, back.server_machine.as_str()),
            (Kind::Server, "bench-1")
        );
    }

    #[test]
    fn the_node_of_the_drill_head_is_written_only_when_it_is_used_and_is_read_back() {
        let mut c = ConnectionConfig::default();
        assert!(!update_machine_file("", &c.machine_file_pairs()).contains("head_node"));
        c.head_node = HeadNode::Direct;
        c.head_address = "192.168.0.60".into();
        c.head_token = "abcdefgh12".into();
        c.head_camera = true;
        let back = parse(&update_machine_file("", &c.machine_file_pairs())).unwrap();
        assert_eq!(
            (
                back.head_node,
                back.head_address.as_str(),
                back.head_token.as_str(),
                back.head_camera
            ),
            (HeadNode::Direct, "192.168.0.60", "abcdefgh12", true)
        );
        assert!(parse("head_node = sideways").is_err());
        assert_eq!(
            parse("head_node = server").unwrap().head_node,
            HeadNode::Server
        );
    }

    #[test]
    fn the_certificate_of_the_head_node_is_read_written_and_taken_out_when_cleared() {
        let digits = "0123456789abcdef".repeat(4);
        let shown: String = digits
            .to_ascii_uppercase()
            .as_bytes()
            .chunks(2)
            .map(|pair| String::from_utf8_lossy(pair).into_owned())
            .collect::<Vec<_>>()
            .join(":");
        let old = format!(
            "head_node = direct\nhead_address = https://head.local\nhead_certificate = {shown}\n"
        );
        let mut c = parse(&old).unwrap();
        assert_eq!(c.head_certificate, digits);
        let text = update_machine_file("", &c.machine_file_pairs());
        assert_eq!(parse(&text).unwrap().head_certificate, digits);
        c.head_certificate.clear();
        let cleared = update_machine_file(&old, &c.machine_file_pairs());
        assert!(!cleared.contains("head_certificate"), "{cleared}");
        assert!(!update_machine_file("", &c.machine_file_pairs()).contains("head_certificate"));
        for wrong in ["abc", "zz", "eh3d-pin:short"] {
            let why = parse(&format!("head_certificate = {wrong}")).unwrap_err();
            assert!(why.contains("head_certificate must be"), "{why}");
        }
        let code = format!("eh3d-pin:{}=", "A".repeat(43));
        assert_eq!(head_certificate_value(&code), Some(code.clone()));
    }

    #[test]
    fn a_saved_connection_replaces_the_file_whole_leaves_no_temporary_file_and_is_private() {
        let dir = std::env::temp_dir().join(format!("eh3d-conn-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("machine.cfg");
        let c = ConnectionConfig {
            kind: Kind::Node,
            node_address: "192.168.0.50:5800".into(),
            ..Default::default()
        };
        save_connection(Some(&file), &c).unwrap();
        save_connection(Some(&file), &c).unwrap();
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["machine.cfg", "machine.cfg.BAK"]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "{mode:o}");
        }
        // a folder cannot be replaced by a file: the error is returned and no temporary file stays
        let folder = dir.join("folder");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(save_connection(Some(&folder), &c).is_err());
        assert!(std::fs::read_dir(&dir).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_connection_is_saved_in_a_file_that_may_not_exist_yet() {
        let dir = std::env::temp_dir().join(format!("eh3d-conn-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("sub").join("machine.cfg");
        let c = ConnectionConfig {
            kind: Kind::Node,
            node_address: "192.168.0.50:5800".into(),
            ..Default::default()
        };
        save_connection(Some(&file), &c).unwrap();
        let back = load(Some(&file)).unwrap();
        assert_eq!(
            (back.kind, back.node_address.as_str()),
            (Kind::Node, "192.168.0.50:5800")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_mark_a_comment_and_a_cleared_address_are_read_and_kept_as_written() {
        let c = parse("\u{feff}connection = node   # the shop\nnode_address = 10.0.0.1:1 # old\nnode_token = a #b\n")
            .unwrap();
        assert_eq!(c.kind, Kind::Node);
        assert_eq!(c.node_address, "10.0.0.1:1");
        assert_eq!(c.node_token, "a #b");
        assert!(parse("head_camera = perhaps\n").is_err());
        let dir = std::env::temp_dir().join(format!("eh3d-conn-clear-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("machine.cfg");
        std::fs::write(&file, "node_address = 10.0.0.1:1\n").unwrap();
        save_connection(Some(&file), &ConnectionConfig::default()).unwrap();
        let back = load(Some(&file)).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(back.node_address, "");
    }
}
