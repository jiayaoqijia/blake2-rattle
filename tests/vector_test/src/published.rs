// Copyright 2026 The blake2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Digests and tags that others published.

use crate::sizes::*;
use blake2::digest::{KeyInit, Mac};
use blake2::{Blake2b, Blake2b256, Blake2b512, Blake2bMac512, Digest};

/// Messages, and their BLAKE2b-512 in hexadecimal
const KNOWN: [(&str, &str); 4] = [
    // RFC 7693, appendix A
    (
        "abc",
        "\
        ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d3\
        8aa8dbf1925ab92386edd4009923",
    ),
    // The Rust crate's README, and its tests/data/blake2b_kat.blb
    (
        "hello world",
        "\
        021ced8799296ceca557832ab941a50b4a11f83478cf141f51f933f653ab9fbcc05a037cddbed06e309bf334942c4e58cdf1\
        a46e237911ccd7fcf9787cbc7fd0",
    ),
    (
        "",
        "\
        786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419d25e1031afee585313896444934eb04b903a\
        685b1448b755d56f701afe9be2ce",
    ),
    (
        "The quick brown fox jumps over the lazy dog",
        "\
        a8add4bdddfd93e4877d2746e62817b116364a1fa7bc148d95090bc7333b3673f82401cf7aa2e4cb1ecd90296e3f14cb5413\
        f8ed77be73045b13914cdcd6a918",
    ),
];

/// Some of the 256 known answers of BLAKE2's authors, blake2b-kat.txt, which are also in the Rust crate's
/// tests/data/blake2b_mac_kat.blb: the message and the key count up from 0, and the key has 64 bytes.
const TAGS: [(usize, &str); 7] = [
    (
        0,
        "\
        10ebb67700b1868efb4417987acf4690ae9d972fb7a590c2f02871799aaa4786b5e996e8f0f4eb981fc214b005f42d2ff423\
        3499391653df7aefcbc13fc51568",
    ),
    (
        1,
        "\
        961f6dd1e4dd30f63901690c512e78e4b45e4742ed197c3c5e45c549fd25f2e4187b0bc9fe30492b16b0d0bc4ef9b0f34c70\
        03fac09a5ef1532e69430234cebd",
    ),
    (
        64,
        "\
        65676d800617972fbd87e4b9514e1c67402b7a331096d3bfac22f1abb95374abc942f16e9ab0ead33b87c91968a6e509e119\
        ff07787b3ef483e1dcdccf6e3022",
    ),
    (
        127,
        "\
        76d2d819c92bce55fa8e092ab1bf9b9eab237a25267986cacf2b8ee14d214d730dc9a5aa2d7b596e86a1fd8fa0804c77402d\
        2fcd45083688b218b1cdfa0dcbcb",
    ),
    (
        128,
        "\
        72065ee4dd91c2d8509fa1fc28a37c7fc9fa7d5b3f8ad3d0d7a25626b57b1b44788d4caf806290425f9890a3a2a35a905ab4\
        b37acfd0da6e4517b2525c9651e4",
    ),
    (
        129,
        "\
        64475dfe7600d7171bea0b394e27c9b00d8e74dd1e416a79473682ad3dfdbb706631558055cfc8a40e07bd015a4540dcdea1\
        5883cbbf31412df1de1cd4152b91",
    ),
    (
        255,
        "\
        142709d62e28fcccd0af97fad0f8465b971e82201dc51070faa0372aa43e92484be1c1e73ba10906d5d1853db6a4106e0a7b\
        f9800d373d6dee2d46d62ef2a461",
    ),
];

/// The digest of all digests in the self-test of RFC 7693, appendix E
const ALL: &str = "c23a7800d98123bd10f506c61e29da5603d763b8bbad2e737f5e765a7bccd475";

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

fn same(what: &str, digest: &[u8], wanted: &str) -> usize {
    if hex(digest) == wanted {
        0
    } else {
        println!("wrong: {}", what);
        1
    }
}

/// The bytes of the RFC's `selftest_seq`
fn sequence(len: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut a = 0xdead_4badu32.wrapping_mul(len as u32);
    let mut b = 1u32;
    for _ in 0..len {
        let t = a.wrapping_add(b);
        a = b;
        b = t;
        out.push((t >> 24) as u8);
    }
    out
}

/// The RFC's self-test: digests of four lengths for messages of six lengths, with and without a key
macro_rules! self_test {
    ($($size:literal $hash:ty, $mac:ty;)*) => {{
        let mut all = Blake2b256::new();
        $(
            for len in [0, 3, 128, 129, 255, 1024] {
                let message = sequence(len);
                all.update(&<$hash>::digest(&message)[..]);
                let mac = <$mac as KeyInit>::new_from_slice(&sequence($size)).unwrap();
                all.update(&mac.chain_update(&message).finalize().into_bytes()[..]);
            }
        )*
        all.finalize()
    }};
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    for (message, digest) in KNOWN {
        wrong += same(message, &Blake2b512::digest(message)[..], digest);
    }
    let mut counting = [0u8; 256];
    for i in 0..256 {
        counting[i] = i as u8;
    }
    for (len, tag) in TAGS {
        let mac = <Blake2bMac512 as KeyInit>::new_from_slice(&counting[..64]).unwrap();
        wrong += same("a known answer with a key", &mac.chain_update(&counting[..len]).finalize().into_bytes()[..], tag);
    }
    let all = self_test! {
        20 Blake2b160, Mac160;
        32 Blake2b256, Mac256;
        48 Blake2b384, Mac384;
        64 Blake2b<64>, Blake2bMac512;
    };
    wrong += same("the self-test of RFC 7693", &all[..], ALL);
    (wrong, KNOWN.len() + TAGS.len() + 1)
}
