// =============================================================================
// EH3D-DRILLPRO - protocol/tests/node.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The link to the EH3D-NODE-BUNGARD: the frames (with the vectors the node's firmware tests use too), the
//! decoder, and `NodeTransport` against a stand-in node on the local machine.
#![cfg(feature = "node")]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use eh3d_drillpro_protocol::bits::Z_POS;
use eh3d_drillpro_protocol::link_auth;
use eh3d_drillpro_protocol::node::{connect_stream, crc16, encode, kind, Decoder, NodeTransport};
use eh3d_drillpro_protocol::{run_steps, Step, Transport};

#[test]
fn crc_and_frame_match_the_firmware_vectors() {
    assert_eq!(crc16(b"123456789"), 0x29B1);
    let f = encode(kind::WRITE, &[0x43, 0x00, 0x43, 0xFF]).unwrap();
    assert_eq!(
        f,
        vec![0xB5, 0x05, 0x04, 0x00, 0x43, 0x00, 0x43, 0xFF, 0xE7, 0x3D]
    );
    assert_eq!(encode(kind::PING, &[]).unwrap().len(), 6);
    assert!(encode(kind::WRITE, &vec![0; 2049]).is_none());
    assert!(encode(kind::WRITE, &vec![0; 2048]).is_some());
}

#[test]
fn decoder_handles_split_garbage_and_damaged_frames() {
    let a = encode(kind::ARM, &[]).unwrap();
    let w = encode(kind::WRITE, &[1, 2, 3]).unwrap();
    // split across feeds
    let mut d = Decoder::default();
    d.feed(&w[..3]);
    assert!(d.next_frame().is_none());
    d.feed(&w[3..]);
    let f = d.next_frame().unwrap();
    assert_eq!((f.kind, f.payload), (kind::WRITE, vec![1, 2, 3]));
    assert!(d.next_frame().is_none());

    // garbage and a false start of frame (0xB5 0xFF 0xB5 0x02 would claim 693 bytes), then two real frames
    let mut stream = vec![0x00, 0x13, 0xB5, 0xFF];
    stream.extend(&a);
    stream.extend(&w);
    stream.extend(vec![0u8; 800]);
    stream.extend(encode(kind::PING, &[]).unwrap());
    let mut d = Decoder::default();
    d.feed(&stream);
    let kinds: Vec<u8> = std::iter::from_fn(|| d.next_frame())
        .map(|f| f.kind)
        .collect();
    assert_eq!(kinds, vec![kind::ARM, kind::WRITE, kind::PING]);

    // a damaged byte drops the frame and is counted
    let mut bad = encode(kind::WRITE, &[1, 2, 3]).unwrap();
    bad[5] ^= 1;
    let mut d = Decoder::default();
    d.feed(&bad);
    assert!(d.next_frame().is_none());
    assert!(d.damaged >= 1);
}

struct FakeNode {
    addr: SocketAddr,
    received: Arc<Mutex<Vec<u8>>>,
    seen: Arc<Mutex<Vec<u8>>>, // the kinds of frames received, in order (the frames a seal carries, opened)
    outer: Arc<Mutex<Vec<u8>>>, // the kinds of frames as they came on the wire
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Drop for FakeNode {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// A stand-in for the node: sends a Challenge, takes the proof of `token` (HelloMac) and then only sealed frames, reports
/// `capacity`, takes Write bytes only while armed and answers every Write with a Status that says everything has been sent.
fn fake_node(token: &'static str, capacity: u32) -> FakeNode {
    fake_node_with(token, capacity, true)
}

/// The same; with `challenge` false it is a node of an older firmware: no Challenge, and the token in the clear (Hello).
fn fake_node_with(token: &'static str, capacity: u32, challenge: bool) -> FakeNode {
    fake_node_full(token, capacity, challenge, true)
}

/// The same; with `answer_writes` false it says nothing after a Write, as the real node does between two of its periodic reports.
fn fake_node_full(
    token: &'static str,
    capacity: u32,
    challenge: bool,
    answer_writes: bool,
) -> FakeNode {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let received = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let outer = Arc::new(Mutex::new(Vec::new()));
    let (rc, sn, st, ou) = (received.clone(), seen.clone(), stop.clone(), outer.clone());
    let handle = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        let nonce: [u8; 16] = core::array::from_fn(|i| (i as u8) ^ 0x5a);
        if challenge {
            s.write_all(&encode(kind::CHALLENGE, &nonce).unwrap())
                .unwrap();
        }
        let mut key: Option<[u8; 32]> = None;
        let mut counter = 1u32;
        let mut d = Decoder::default();
        let (mut authed, mut armed) = (false, false);
        let status = |sent: usize, armed: bool| {
            let mut p = Vec::new();
            p.extend(0u32.to_le_bytes());
            p.extend((sent as u32).to_le_bytes());
            p.push(armed as u8);
            p.push(0x08); // DCD
            encode(kind::STATUS, &p).unwrap()
        };
        let mut buf = [0u8; 4096];
        while !st.load(Ordering::Relaxed) {
            match s.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => d.feed(&buf[..n]),
                Err(_) => {}
            }
            while let Some(mut f) = d.next_frame() {
                ou.lock().unwrap().push(f.kind);
                if let Some(k) = key {
                    // a sealed session: everything comes sealed, with the next counter, or the link is closed
                    match (f.kind, link_auth::open(&k, counter, &f.payload)) {
                        (kind::SEALED, Some((inner, payload))) => {
                            counter += 1;
                            f.kind = inner;
                            f.payload = payload;
                        }
                        (kind::SEALED, None) => {
                            s.write_all(&encode(kind::ERROR, &[13]).unwrap()).unwrap();
                            return;
                        }
                        _ => {
                            s.write_all(&encode(kind::ERROR, &[14]).unwrap()).unwrap();
                            continue;
                        }
                    }
                }
                sn.lock().unwrap().push(f.kind);
                let info = |s: &mut std::net::TcpStream, armed: bool| {
                    let mut p = vec![0, 0, 1];
                    p.extend(38_400u32.to_le_bytes());
                    p.extend(capacity.to_le_bytes());
                    s.write_all(&encode(kind::INFO, &p).unwrap()).unwrap();
                    s.write_all(&status(0, armed)).unwrap();
                };
                match f.kind {
                    kind::HELLO_MAC if challenge && !authed => {
                        if f.payload == link_auth::hello_mac(token, &nonce) {
                            authed = true;
                            key = Some(link_auth::session_key(token, &nonce));
                            info(&mut s, armed);
                        } else {
                            s.write_all(&encode(kind::ERROR, &[2]).unwrap()).unwrap();
                        }
                    }
                    // the newer node takes the token in the clear only from an open node's empty Hello
                    kind::HELLO if challenge => {
                        s.write_all(&encode(kind::ERROR, &[12]).unwrap()).unwrap();
                    }
                    kind::HELLO => {
                        if f.payload == token.as_bytes() {
                            authed = true;
                            info(&mut s, armed);
                        } else {
                            s.write_all(&encode(kind::ERROR, &[2]).unwrap()).unwrap();
                        }
                    }
                    kind::SPINDLE if authed => {
                        let mut p = vec![0u8; 8];
                        p.push(armed as u8);
                        p.push(0);
                        p.extend(&f.payload[..2]);
                        p.push(*f.payload.get(2).unwrap_or(&0));
                        s.write_all(&encode(kind::STATUS, &p).unwrap()).unwrap();
                    }
                    kind::STOP_ON_HOME if authed => {
                        s.write_all(&encode(kind::HOME_SEEN, &[0b101]).unwrap())
                            .unwrap();
                    }
                    // the real node says it is armed in its next periodic report
                    kind::ARM if authed => {
                        armed = true;
                        let total = rc.lock().unwrap().len();
                        s.write_all(&status(total, armed)).unwrap();
                    }
                    kind::DISARM if authed => armed = false,
                    kind::WRITE if authed => {
                        if armed {
                            rc.lock().unwrap().extend(&f.payload);
                            let total = rc.lock().unwrap().len();
                            if answer_writes {
                                s.write_all(&status(total, armed)).unwrap();
                            }
                        } else {
                            s.write_all(&encode(kind::ERROR, &[3]).unwrap()).unwrap();
                        }
                    }
                    _ => {}
                }
            }
        }
    });
    FakeNode {
        addr,
        received,
        seen,
        outer,
        stop,
        handle: Some(handle),
    }
}

#[test]
fn connecting_has_a_limit_and_an_unreachable_node_is_an_error_not_a_wait() {
    // nothing listens on this port of the local machine: refused at once
    let free = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let t = Instant::now();
    assert!(connect_stream(free, Duration::from_millis(500)).is_err());
    assert!(NodeTransport::connect(free, "token").is_err());
    // a name that is not an address is an error too, and a good one connects
    assert!(connect_stream("no such host.invalid:1", Duration::from_millis(500)).is_err());
    let up = TcpListener::bind("127.0.0.1:0").unwrap();
    assert!(connect_stream(up.local_addr().unwrap(), Duration::from_millis(500)).is_ok());
    assert!(t.elapsed() < Duration::from_secs(10));
}

#[test]
fn login_with_the_right_token_gives_the_node_info() {
    let node = fake_node("secret", 4096);
    let t = NodeTransport::connect(node.addr, "secret").unwrap();
    assert_eq!(t.info.version, (0, 0, 1));
    assert_eq!(t.info.baud, 38_400);
    assert_eq!(t.info.queue_capacity, 4096);
}

#[test]
fn login_with_a_wrong_token_is_refused() {
    let node = fake_node("secret", 4096);
    let err = NodeTransport::connect(node.addr, "nope")
        .err()
        .expect("must fail");
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(err.to_string().contains("bad token"));
}

#[test]
fn bytes_are_refused_until_armed_and_then_arrive_in_order_across_chunks() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    assert!(t.write_bytes(&[1, 2, 3]).is_err()); // not armed: nothing is sent
    thread::sleep(Duration::from_millis(100));
    assert!(node.received.lock().unwrap().is_empty());
    assert!(!node.seen.lock().unwrap().contains(&kind::WRITE));

    t.arm().unwrap();
    let data: Vec<u8> = (0..3000u32).map(|i| (i * 7 % 251) as u8).collect();
    t.write_bytes(&data).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while node.received.lock().unwrap().len() < data.len() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(*node.received.lock().unwrap(), data);
}

#[test]
fn the_input_lines_come_from_the_nodes_status() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    thread::sleep(Duration::from_millis(50));
    let s = t.status().unwrap();
    assert!(s.dcd && !s.ri && !s.cts && !s.dsr);
}

#[test]
fn waiting_ends_early_once_the_node_has_put_everything_out() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.arm().unwrap();
    t.write_bytes(&[0x43, 0, 0, 0]).unwrap();
    let start = Instant::now();
    t.sleep_us(5_000_000); // the stream would take 5 s; the node reports it all sent at once
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "waited {:?}",
        start.elapsed()
    );
}

#[test]
fn z_steps_keep_their_time_while_the_node_says_nothing() {
    let node = fake_node_full("t", 4096, true, false);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.arm().unwrap();
    // as in a job, the node's answer is in before the first step (a report from before the arming would disarm the program)
    t.sleep_us(100_000);
    // 200 steps of Z, one byte and 1 ms each: 200 ms as planned, never less
    let steps = vec![
        Step {
            byte: Z_POS,
            delay_us: 1000.0
        };
        200
    ];
    let start = Instant::now();
    run_steps(&mut t, &steps).unwrap();
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(200), "too fast: {took:?}");
    assert!(took < Duration::from_millis(400), "too slow: {took:?}");
    let limit = Instant::now() + Duration::from_secs(5);
    while node.received.lock().unwrap().len() < steps.len() && Instant::now() < limit {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(*node.received.lock().unwrap(), vec![Z_POS; 200]);
}

#[test]
fn a_slow_step_is_not_cut_short_because_the_node_has_put_its_byte_out() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.arm().unwrap();
    t.sleep_us(100_000);
    // below 16 steps a second the pause after a single byte is longer than the early end of a stream
    let start = Instant::now();
    for _ in 0..3 {
        t.write_byte(Z_POS).unwrap();
        t.sleep_us(150_000);
    }
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(450), "waited {took:?}");
}

#[test]
fn a_node_that_closes_the_link_is_reported() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.arm().unwrap();
    drop(node); // the stand-in node goes away
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut failed = false;
    while Instant::now() < deadline {
        if t.status().is_err() {
            failed = true;
            break;
        }
    }
    assert!(failed);
}

#[test]
fn the_spindle_speed_and_direction_go_to_the_node_and_come_back_in_the_status() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.set_spindle(18_000, true).unwrap();
    for _ in 0..50 {
        let _ = t.take_rx();
        if t.spindle() == (18_000, true) {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(t.spindle(), (18_000, true));
    assert!(node.seen.lock().unwrap().contains(&kind::SPINDLE));
}

#[test]
fn a_stop_on_home_request_is_answered_with_the_lamps_that_were_lit() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.stop_on_home(0b011).unwrap();
    let mut seen = None;
    for _ in 0..50 {
        seen = t.take_home_seen();
        if seen.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(seen, Some(0b101));
    assert_eq!(t.lamps(), 0b101);
    assert_eq!(t.take_home_seen(), None); // only once
}

#[test]
fn a_queued_spindle_command_carries_the_flag_and_the_status_says_when_the_node_is_finishing() {
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.spindle_at_end_of_queue(12_000, true).unwrap();
    for _ in 0..50 {
        let _ = t.take_rx();
        if t.spindle() == (12_000, true) {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    // the stand-in answers every Spindle frame with a Status that repeats its payload: the speed and the direction came back
    assert_eq!(t.spindle(), (12_000, true));
    assert!(!t.draining());
}

#[test]
fn a_pause_the_machine_needs_is_not_cut_short_when_the_node_has_put_the_byte_out() {
    use eh3d_drillpro_protocol::latches::{run_ops, Op};
    let node = fake_node("t", 4096);
    let mut t = NodeTransport::connect(node.addr, "t").unwrap();
    t.arm().unwrap();
    let start = Instant::now();
    // the spindle's run bit, and the time it takes to reach its speed
    run_ops(
        &mut t,
        &[Op::Send(0x90), Op::WaitUs(600_000), Op::Send(0x9F)],
    )
    .unwrap();
    assert!(
        start.elapsed() >= Duration::from_millis(600),
        "waited {:?}",
        start.elapsed()
    );
    let limit = Instant::now() + Duration::from_secs(5);
    while node.received.lock().unwrap().len() < 2 && Instant::now() < limit {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(node.received.lock().unwrap().as_slice(), [0x90, 0x9F]);
}

#[test]
fn the_token_is_proved_and_never_sent_and_every_later_frame_goes_sealed() {
    let node = fake_node("secret", 4096);
    let mut t = NodeTransport::connect(node.addr, "secret").unwrap();
    assert!(t.sealed());
    t.arm().unwrap();
    t.write_bytes(&[1, 2, 3]).unwrap();
    t.sleep_us(100_000);
    assert_eq!(*node.received.lock().unwrap(), vec![1, 2, 3]);
    // the first frame is the proof, every frame after it is sealed (the stand-in opened them with the counter it expected)
    let outer = node.outer.lock().unwrap().clone();
    assert_eq!(outer[0], kind::HELLO_MAC);
    assert!(
        outer.len() >= 3 && outer[1..].iter().all(|k| *k == kind::SEALED),
        "{outer:?}"
    );
    let seen = node.seen.lock().unwrap().clone();
    assert!(!seen.contains(&kind::HELLO), "{seen:?}");
    assert!(
        seen.contains(&kind::ARM) && seen.contains(&kind::WRITE),
        "{seen:?}"
    );
}

#[test]
fn a_wrong_token_gives_a_wrong_proof_and_is_refused() {
    let node = fake_node("secret", 4096);
    let err = NodeTransport::connect(node.addr, "nope")
        .err()
        .expect("must fail");
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(err.to_string().contains("bad token"), "{err}");
}

#[test]
fn a_node_without_a_challenge_does_not_get_the_token_unless_the_setting_allows_it() {
    let node = fake_node_with("secret", 4096, false);
    let err = NodeTransport::connect(node.addr, "secret")
        .err()
        .expect("must fail");
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(err.to_string().contains("node_plain_token"), "{err}");
    assert!(node.seen.lock().unwrap().is_empty(), "nothing was sent");
    drop(node);
    // the bench setting: the old greeting, unsealed
    let node = fake_node_with("secret", 4096, false);
    let t = NodeTransport::connect_with(node.addr, "secret", true).unwrap();
    assert!(!t.sealed());
    assert_eq!(*node.seen.lock().unwrap(), vec![kind::HELLO]);
}

#[test]
fn with_a_challenge_the_proof_is_used_even_when_the_clear_token_is_allowed() {
    // the setting does not matter when the node sends a Challenge: the proof is always used
    let node = fake_node("secret", 4096);
    let t = NodeTransport::connect_with(node.addr, "secret", true).unwrap();
    assert!(t.sealed());
}
