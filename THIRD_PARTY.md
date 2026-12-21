# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

By the same author, under the GNU General Public License, version 3. These files come from its folder
[`blake2`](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/blake2), at commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, and have its copyright line:

| Files | Changes |
|:--|:--|
| `blake2/src/compression.rt`, and in `blake2/proofs` `Compression`, `Lists`, `Rotations` and `Rounds` | None but copyright lines and the visibility of `IV` |
| `blake2/specs/Rfc7693.antt` | It was `specs/Lib.antt` there. Without the encoding of Ethereum's contract, and with section 3.3 of the RFC |
| `blake2/src/bytes.rt`, `blake2/src/tests.rt`, `blake2/src/lib.rt`, and in `blake2/proofs` `Bytes`, `Checks`, `Invariants` and `Lib` | Without Ethereum's contract, and with additions |

evm-rattle names [RFC 7693](https://www.rfc-editor.org/rfc/rfc7693) as the source of these files. It is a published
algorithm, and none of the RFC's C code is here. The tests in `blake2/src/tests.rt` have the examples of
[EIP-152](https://eips.ethereum.org/EIPS/eip-152), which is in the public domain (CC0).

## openssl-rattle and ripemd-rattle

By the same author, under the GNU General Public License, version 3. The lemma `put-is` in `blake2/proofs/Chain.antt`
comes from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle). The trait `Digest` in
`blake2/src/digest.rt`, the tests against the Rust crate and the benchmarks are adapted from
[ripemd-rattle](https://github.com/jiayaoqijia/ripemd-rattle).

## The Rust crates `blake2` and `digest`

By the RustCrypto developers, under the [MIT](licenses/blake2/LICENSE-MIT) or
[Apache-2.0](licenses/blake2/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `blake2/src/digest.rt` | The names and signatures of `Digest`, `Mac`, `KeyInit`, `CtOutput` and the errors in `digest`, and the texts of the errors |
| `blake2/src/hasher.rt`, `blake2/src/mac.rt` | The names and signatures of `Blake2b` and `Blake2bMac` in `blake2` 0.11.0, and what `{:?}` prints |
| `tests/vector_test/src/published.rs` | Three messages of its tests and its README |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The known answers of BLAKE2's authors

`tests/vector_test/src/published.rs` has seven of the 256 answers of `blake2b-kat.txt` in
[BLAKE2's repository](https://github.com/BLAKE2/BLAKE2), which is in the public domain (CC0). The same file follows the
self-test of RFC 7693, appendix E, whose code is under the
[Simplified BSD License](https://trustee.ietf.org/license-info) of the IETF Trust.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
