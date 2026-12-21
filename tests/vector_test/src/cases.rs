// Copyright 2026 The blake2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes of one line of the test file, one digest or tag after the other. tests/oracle compiles this file too,
// against the Rust crate, so both programs make the same calls.

use crate::bytes;
use crate::sizes::*;
use blake2::digest::{KeyInit, Mac};
use blake2::{Blake2b128, Blake2b256, Blake2b512, Blake2bMac512, Digest};

pub fn results(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    match kind {
        b'w' => whole(&data),
        b'p' => pieces(&data, &bytes::cuts(seed, len), seed),
        b's' => small(&data, (seed % 260 + 1) as usize),
        _ => keyed(&data, &bytes::cuts(seed, len), seed),
    }
}

/// One message at once, for each length of a digest
fn whole(data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&Blake2b512::digest(data)[..]);
    out.extend_from_slice(&Blake2b384::digest(data)[..]);
    out.extend_from_slice(&Blake2b256::digest(data)[..]);
    out.extend_from_slice(&Blake2b224::digest(data)[..]);
    out.extend_from_slice(&Blake2b160::digest(data)[..]);
    out.extend_from_slice(&Blake2b128::digest(data)[..]);
    out.extend_from_slice(&Blake2b512::new_with_prefix(data).finalize()[..]);
    let mut hasher = Blake2b256::default();
    hasher.update(data);
    out.push(<Blake2b256 as Digest>::output_size() as u8);
    out.extend_from_slice(&hasher.finalize()[..]);
    out
}

/// The same message in pieces, by a hasher that gets others before it, and a copy that goes on in another way
fn pieces(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = Blake2b512::new();
    let mut digest = Blake2b512::digest(b"");
    for round in 0..3 {
        let mut from = 0;
        for (i, &to) in cuts.iter().enumerate() {
            hasher.update(&data[from..to]);
            from = to;
            if (seed >> i) % 4 == round {
                let mut other = hasher.clone();
                other.update(&data[..to / 2]);
                out.extend_from_slice(&other.chain_update("another ending").finalize()[..]);
            }
        }
        match round {
            0 => digest = hasher.finalize_reset(),
            1 => hasher.finalize_into_reset(&mut digest),
            _ => hasher.clone().finalize_into(&mut digest),
        }
        out.extend_from_slice(&digest[..]);
    }
    hasher.reset();
    out.extend_from_slice(&hasher.finalize()[..]);
    out
}

/// Pieces of one length
fn small(data: &[u8], piece: usize) -> Vec<u8> {
    let mut hasher = Blake2b256::new();
    for chunk in data.chunks(piece) {
        hasher.update(chunk);
    }
    hasher.finalize()[..].to_vec()
}

/// Tags, under a key of 1 to 64 bytes. `out` gets a byte for each check of a tag: 1 if it is accepted.
macro_rules! tags {
    ($out:ident, $key:ident, $data:ident, $cuts:ident, $seed:ident, $($mac:ident)*) => { $(
        let mut mac = match <$mac as KeyInit>::new_from_slice($key) {
            Ok(mac) => mac,
            Err(_) => return Vec::new(),
        };
        let mut from = 0;
        for &to in $cuts {
            mac.update(&$data[from..to]);
            from = to;
        }
        let tag = mac.clone().finalize().into_bytes();
        $out.extend_from_slice(&tag[..]);
        $out.push(mac.clone().verify_slice(&tag[..]).is_ok() as u8);
        $out.push(mac.clone().verify_slice(&tag[1..]).is_ok() as u8);
        $out.push(mac.clone().verify_slice(b"").is_ok() as u8);
        $out.push(mac.clone().verify(&tag).is_ok() as u8);
        let mut wrong = tag.clone();
        let at = ($seed >> 8) as usize % wrong.len();
        wrong[at] ^= 1 << ($seed % 8);
        $out.push(mac.clone().verify(&wrong).is_ok() as u8);
        $out.push(mac.clone().verify_slice(&wrong[..]).is_ok() as u8);
        $out.push((mac.clone().finalize() == mac.clone().finalize()) as u8);
        $out.push((mac.clone().finalize() == mac.chain_update("x").finalize()) as u8);
    )* };
}

fn keyed(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let all = bytes::bytes(2, seed ^ 1, 64);
    let key = &all[..(seed >> 20) as usize % 64 + 1];
    tags!(out, key, data, cuts, seed, Blake2bMac512 Mac384 Mac256 Mac224 Mac160 Mac128);

    let mut whole = [0u8; 64];
    whole.copy_from_slice(&all);
    let mac = <Blake2bMac512 as KeyInit>::new(&whole.into());
    out.extend_from_slice(format!("{:?} {:?}", mac, mac.clone().finalize()).as_bytes());
    out.extend_from_slice(&mac.chain_update(data).finalize().into_bytes()[..]);

    // Longer keys are refused.
    let long = vec![7u8; 65 + seed as usize % 100];
    match <Blake2bMac512 as KeyInit>::new_from_slice(&long) {
        Ok(_) => out.push(1),
        Err(error) => out.extend_from_slice(format!("{:?} {}", error, error).as_bytes()),
    }
    let error = <Blake2bMac512 as KeyInit>::new(&whole.into()).verify_slice(b"no").unwrap_err();
    out.extend_from_slice(format!("{:?} {}", error, error).as_bytes());
    out
}
