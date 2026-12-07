// EH3D-DRILLPRO - the proof of the token on the link to the EH3D-NODE-BUNGARD and the seal of every frame after it.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE

//! The token of the node never travels. When the program connects, the node sends a Challenge with a nonce of 16 bytes,
//! new for every connection; the program answers with HelloMac, `HMAC-SHA256(token, "eh3d-bungard-hello" | nonce)`, and
//! from then on wraps every frame in a Sealed frame:
//!
//! ```text
//! K      = HMAC-SHA256(token, "eh3d-bungard-session" | nonce)
//! Sealed = counter (u32 LE, 1, 2, 3...) | type (1 byte) | payload | tag (16 bytes)
//! tag    = the first 16 bytes of HMAC-SHA256(K, counter | type | payload)
//! ```
//!
//! A frame somebody changed, sent again or left out is refused by the node and the connection is closed. The replies of
//! the node are not sealed: they tell the state of the machine and move nothing. The code is the same as the node's
//! (`core/link_auth.hpp`) and is checked against the shared vectors of `tests/testdata/frames.json`.
//!
//! SHA-256 and HMAC are written here so the protocol crate keeps no dependency; they are checked against the published
//! test values (FIPS 180-4 and RFC 4231).

/// Bytes of the nonce of a Challenge.
pub const NONCE_BYTES: usize = 16;
/// Bytes of the proof in a HelloMac.
pub const MAC_BYTES: usize = 32;
/// Bytes of the tag at the end of a Sealed frame.
pub const TAG_BYTES: usize = 16;
/// What a seal adds to the frame it carries: the counter, the type and the tag.
pub const SEAL_OVERHEAD: usize = 4 + 1 + TAG_BYTES;

const HELLO_LABEL: &[u8] = b"eh3d-bungard-hello";
const SESSION_LABEL: &[u8] = b"eh3d-bungard-session";

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 of `parts` taken one after the other.
pub fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let total: usize = parts.iter().map(|p| p.len()).sum();
    let mut data = Vec::with_capacity(total + 72);
    for p in parts {
        data.extend_from_slice(p);
    }
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&((total as u64) * 8).to_be_bytes());
    for block in data.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// HMAC-SHA256 of `parts` (taken one after the other) with `key`.
pub fn hmac_sha256(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..32].copy_from_slice(&sha256(&[key]));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner_pad: Vec<u8> = block.iter().map(|b| b ^ 0x36).collect();
    let outer_pad: Vec<u8> = block.iter().map(|b| b ^ 0x5c).collect();
    let mut inner_parts: Vec<&[u8]> = vec![&inner_pad];
    inner_parts.extend_from_slice(parts);
    let inner = sha256(&inner_parts);
    sha256(&[&outer_pad, &inner])
}

/// What the program sends in HelloMac for the nonce of the Challenge.
pub fn hello_mac(token: &str, nonce: &[u8; NONCE_BYTES]) -> [u8; MAC_BYTES] {
    hmac_sha256(token.as_bytes(), &[HELLO_LABEL, nonce])
}

/// The key the frames of this session are sealed with.
pub fn session_key(token: &str, nonce: &[u8; NONCE_BYTES]) -> [u8; 32] {
    hmac_sha256(token.as_bytes(), &[SESSION_LABEL, nonce])
}

/// The payload of a Sealed frame that carries a frame of type `kind` with `payload`, number `counter` of the session.
pub fn seal(key: &[u8; 32], counter: u32, kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + SEAL_OVERHEAD);
    out.extend_from_slice(&counter.to_le_bytes());
    out.push(kind);
    out.extend_from_slice(payload);
    let tag = hmac_sha256(key, &[&out]);
    out.extend_from_slice(&tag[..TAG_BYTES]);
    out
}

/// Opens a sealed payload, as the node does: the type and the inner payload, only when the counter is `expected` and the tag is right.
pub fn open(key: &[u8; 32], expected: u32, sealed: &[u8]) -> Option<(u8, Vec<u8>)> {
    if sealed.len() < SEAL_OVERHEAD {
        return None;
    }
    let (head, tag) = sealed.split_at(sealed.len() - TAG_BYTES);
    let want = hmac_sha256(key, &[head]);
    let diff = want[..TAG_BYTES]
        .iter()
        .zip(tag)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b));
    let counter = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    if diff != 0 || counter != expected {
        return None;
    }
    Some((head[4], head[5..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_gives_the_published_values() {
        assert_eq!(
            hex(&sha256(&[b""])),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(&[b"abc"])),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // two blocks, and the same text in pieces
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        let want = "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1";
        assert_eq!(hex(&sha256(&[long])), want);
        assert_eq!(hex(&sha256(&[&long[..10], &long[10..]])), want);
    }

    #[test]
    fn hmac_gives_the_values_of_rfc_4231() {
        // test case 2
        assert_eq!(
            hex(&hmac_sha256(b"Jefe", &[b"what do ya want for nothing?"])),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        // test case 6: a key longer than a block
        assert_eq!(
            hex(&hmac_sha256(
                &[0xaa; 131],
                &[b"Test Using Larger Than Block-Size Key - Hash Key First"]
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn a_sealed_frame_opens_once_with_its_counter_and_not_after_a_change() {
        let nonce: [u8; 16] = core::array::from_fn(|i| i as u8);
        let key = session_key("secret", &nonce);
        let sealed = seal(&key, 1, 0x02, &[]);
        assert_eq!(sealed.len(), SEAL_OVERHEAD);
        assert_eq!(open(&key, 1, &sealed), Some((0x02, Vec::new())));
        assert_eq!(open(&key, 2, &sealed), None, "an old counter");
        let mut changed = sealed.clone();
        changed[4] = 0x05;
        assert_eq!(open(&key, 1, &changed), None, "another type");
        assert_eq!(open(&session_key("other", &nonce), 1, &sealed), None);
        assert_eq!(open(&key, 1, &sealed[..SEAL_OVERHEAD - 1]), None);
    }
}
