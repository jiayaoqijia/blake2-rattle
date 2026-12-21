// Copyright 2026 The blake2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `blake2` 0.11.0 gives.
//!
//! A line is `KIND PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. PATTERN, SEED and
//! LENGTH name the message and its pieces (`bytes.rs`). The kinds are:
//!
//! - `w`: one message at once, for each length of a digest
//! - `p`: the message in pieces, with copies of the hasher that go on in another way, three times by the same hasher
//! - `s`: the message in pieces of one length from 1 to 260 bytes
//! - `k`: tags under a key, and what is accepted as a tag

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;
mod sizes;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261221 };

    let mut lengths: Vec<usize> = (0..=700).collect();
    lengths.extend([65_535, 65_536, 65_537, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..200 {
        lengths.push((700 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for pattern in 0..5 {
            for kind in [b'w', b'p', b's', b'k'] {
                let seed = random.next();
                write!(out, "{} {pattern} {seed} {len} ", kind as char).unwrap();
                for byte in cases::results(kind, pattern, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
