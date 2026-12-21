<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">blake2-rattle</h1>

<p align="center">
  <strong>BLAKE2b with and without a key, proved equal to its definition in RFC 7693</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/RustCrypto/hashes/tree/master/blake2"><code>blake2</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20blake2%200.11.0-18%2C140%20cases-blue" alt="tested against blake2 0.11.0: 18,140 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> - **Tested and not proved:** that the results are those of the Rust crate, and what `{:?}` prints.
> - **Missing:** BLAKE2s, salts and personalization, and digests of other lengths than 16, 20, 28, 32, 48 and 64 bytes,
>   all of which the crate also has. [The rest](#what-is-missing).
> - **The proofs say nothing about time**, not even for the comparison of tags, and a key isn't erased from memory.

BLAKE2b is a fast hash function for 64-bit processors. With a key it is also a message authentication code, without a
construction such as HMAC around it. This library computes both with the interface of the Rust crate, so the message
may come at once or in pieces.

```rust
use blake2::digest::{KeyInit, Mac};
use blake2::{Blake2b256, Blake2bMac, Digest};

let mut hasher = Blake2b256::new();
hasher.update(b"hello ");
hasher.update("world");
let checksum: [u8; 32] = hasher.finalize();
assert!(checksum[..4] == [0x25, 0x6c, 0x83, 0xb2]);

// With a key of 1 to 64 bytes, and a tag of 32
let mac = Blake2bMac::<32>::new_from_slice(&[7; 32]).unwrap().chain_update(b"pay 5 to Ada");
let tag = mac.clone().finalize().into_bytes();
assert!(mac.clone().verify_slice(&tag).is_ok());
assert!(mac.verify_slice(&tag[..16]).is_err());
```

| Claim | Basis |
|:--|:--|
| The digest is the one that [RFC 7693](https://www.rfc-editor.org/rfc/rfc7693) defines, for every key, every message of whole bytes and every way to cut it into pieces | **Proved** |
| `verify` and `verify_slice` accept the whole tag of the message, and nothing else | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 18,140 cases, and 12 published results | **Tested** |
| It takes 1.0 to 1.2 times as long as the Rust crate | **Measured**, on one machine |
| The time of a call doesn't depend on the key, the message or the tag | **No claim** |
| It is hard to find two messages with one digest, or a tag without the key | **No claim** |

**Related work.**
[johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/cryptography/hashes/blake2.rt)
also has BLAKE2 in Rattle, and
[joshuaTTL/evm-rattle](https://github.com/joshuaTTL/evm-rattle/tree/1d129db617c9990e59bea24f4829e3adf5fc7452/precompiles)
has its compression function, which one of Ethereum's precompiled contracts runs. This library has the whole function
with its contracts, takes a message in pieces, and has the interface of the Rust crate.
[blake3-rattle](https://github.com/jiayaoqijia/blake3-rattle), by the same author, has the successor of BLAKE2.

## Features

- **The interface of `blake2` 0.11.0**: `Blake2b128`, `Blake2b256`, `Blake2b512` and `Blake2bMac512`, with the traits
  `Digest`, `KeyInit` and `Mac`, and other lengths as `Blake2b<48>` or `Blake2bMac<32>`.
- **With a key and without.** The contract of `verify` says that it accepts one string of bytes only.
- **Proved from a short definition** with the names of the RFC, which the proof checker also runs on published examples.
- **`compress`**, the function F with any number of rounds, which EIP-152 needs.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/blake2-rattle.git
cd blake2-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel test //blake2:blake2_test
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/blake2.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/blake2.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "blake2_rattle")
local_path_override(module_name = "blake2_rattle", path = "../blake2-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@blake2_rattle//blake2",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of BLAKE2b on numbers and lists of bytes, [`blake2/specs/Rfc7693.antt`](blake2/specs/Rfc7693.antt), with the
names and the section numbers of the RFC. These are its main parts:

```
G v a b c d x y =
    let v = set v a ((at v a + at v b + x) % 2 ^ 64) in
    let v = set v d (rotr (bit_xor (at v d) (at v a)) R1) in
    ...

keyed key message = cond (eqb (length key) 0) message (fill key ++ message)

chained h bytes (suc i) = F (chained h bytes i) (block bytes i) ((i + 1) * 128) false

hashed h bytes =
    let last = blocks_in (length bytes) - 1 in
    F (chained h (fill bytes) last) (block (fill bytes) last) (length bytes) true

blake2b nn key message = take nn (to_bytes (hashed (initial (length key) nn) (keyed key message)))
```

[`Checks.antt`](blake2/proofs/Checks.antt) tests this definition without any of the code. The proof checker computes
three digests from it: that of `abc`, which the RFC's appendix A has, that of the empty message, and the one of the
empty message under a key of 64 bytes, which is the first of the known answers of BLAKE2's authors.

```mermaid
flowchart LR
    src["<b>blake2/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>blake2/specs</b><br/>the RFC as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>blake2/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher by the message that it has got, and one with a key by both: `after nn key message` is the
hasher for digests of `nn` bytes after that key and that message, in whatever pieces it came. So every way to cut a
message gives the same digest. `Digest` and `Mac` leave out `nn`, since the type has it.

| Function | Promise |
|:--|:--|
| `Digest::new`, `default`, `reset` | The hasher is `after []` |
| `update`, `chain_update` | From `after message` it becomes `after (message ++ bytes)` |
| `new_with_prefix` | The hasher is `after bytes` |
| `finalize`, `finalize_into` | From `after message` they give `blake2b nn [] message` |
| `finalize_reset`, `finalize_into_reset` | The same, and the hasher is `after []` again |
| `digest` | It gives `blake2b nn [] bytes` |
| `KeyInit::new`, `new_from_slice` | It is `after key []`. `new_from_slice` gives an error exactly for keys of 0 bytes and of more than 64 |
| `Mac::update`, `chain_update` | From `after key message` it becomes `after key (message ++ bytes)` |
| `Mac::finalize` | From `after key message` it gives `blake2b nn key message` |
| `verify`, `verify_slice` | From `after key message` they give `Ok` exactly if the tag is `blake2b nn key message` |
| `==` on tags | True exactly if they are the same bytes |
| `clone` | The same hasher |
| `compress` | The function F of the RFC, with as many rounds as the caller says |

The RFC counts bytes up to 2^128. The hasher counts modulo 2^128, and so does the definition.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the standard, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** The source has no branch and no table index that depends on the bytes of the key,
the message or the tag, only on their lengths, and tags are compared as a whole. But no proof covers that, and the
compiler behind Rattle, rustc, can add branches that the source lacks. The key and the hasher aren't overwritten when
they go away either. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 751 | 292 | 970 |

evm-rattle already had the proof of the compression function, where most of the work is that its twelve rounds take the
words of the block in ten different orders. New here is that the buffer holds what the message says, however it was cut,
and that the last block is known as such only at the end.

## Design

```mermaid
flowchart LR
    key["key<br/>up to 64 bytes"] --> kblock["<b>first block</b><br/>key and zeros"]
    kblock --> buf
    msg["pieces of<br/>the message"] --> buf["<b>buffer</b><br/>up to 128 bytes"]
    msg --> block["block<br/>16 words"]
    buf -- "when more comes" --> block
    buf -- "at the end" --> last["<b>last block</b><br/>with zeros"]
    block --> F["<b>F</b><br/>12 rounds"]
    last -- "with the flag" --> F
    state["hash value<br/>8 words"] --> F
    F --> state
    state --> out["digest<br/>first N bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class kblock,buf,last,F step
    class out done
```

BLAKE2 marks the last block with a flag, and a full block can be the last one. So the hasher holds back a full buffer
until more bytes come. Whole blocks behind it go to F straight from the caller's bytes.

A key takes a block of its own, before the message. If there is no message, that block is the last one.

## API

| Part | Available |
|:--|:--|
| `Digest` | `new`, `new_with_prefix`, `update`, `chain_update`, `finalize`, `finalize_into`, `finalize_reset`, `finalize_into_reset`, `reset`, `output_size`, `digest` |
| `Blake2b<N>`, and its names `Blake2b128`, `Blake2b256`, `Blake2b512` | `Digest`, `Default`, `Clone`, `Debug`, for `N` of 16, 20, 28, 32, 48 and 64 |
| `digest::KeyInit` | `new`, with a key of 64 bytes, and `new_from_slice` |
| `digest::Mac` | `update`, `chain_update`, `finalize`, `verify`, `verify_slice` |
| `Blake2bMac<N>`, and its name `Blake2bMac512` | `KeyInit`, `Mac`, `Clone`, `Debug`, for the same `N` |
| `digest::CtOutput` | `new`, `as_bytes`, `into_bytes`, `==`, `Clone`, `Debug` |
| `digest::InvalidLength`, `digest::MacError` | The errors, with `Debug` and `Display` |
| Not in the Rust crate | `compress`, and `Digest::update_bytes`, which takes a `&[u8]` only |

As in the crate, the methods come from the traits, so your code has to `use` them. `Digest` and `Mac` both have an
`update`, so where both are in scope, take the traits' names if a call is ambiguous.

### What is missing

- BLAKE2s: `Blake2s128`, `Blake2s256` and `Blake2sMac256`.
- Salts and personalization: `new_with_salt_and_personal`.
- Digests of other lengths than 16, 20, 28, 32, 48 and 64 bytes.
- For tags, `finalize_reset`, `reset`, the forms of `verify` that reset, and those that accept a part of a tag,
  `verify_truncated_left` and `verify_truncated_right`.
- The other traits of the crate `digest`: `DynDigest`, `FixedOutput`, `VariableOutput`, `Update`, `Reset`, and the
  object identifiers.
- The feature `zeroize`, which overwrites a hasher when it goes away, and `size_opt`.
- A `no_std` build.

### What differs

- **An empty key is an error here.** The crate's `new_from_slice` takes it, and hashes a block of zeros first. The RFC
  has no such function: there, a key of 0 bytes means no key and no block. Use `Blake2b` for that.
- Lengths are numbers, as in `Blake2b<48>`. In the crate they are types, as in `Blake2b<U48>`.
- A digest is a `[u8; N]`. In the crate it is an `Array` of the crate `hybrid-array`. Code that uses `&digest[..]` works
  with both.
- The number of bytes is counted modulo 2^128, as in the RFC. The crate counts modulo 2^64. No message is that long.
- `Digest`, `KeyInit` and `Mac` are traits of this library, so another library's hash function can't be put in their
  place.

## Use it with an AI model

[`skills/blake2-rattle`](skills/blake2-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/blake2-rattle
/plugin install blake2-rattle@blake2-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/blake2-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that checks the BLAKE2b tag of a message that arrives in pieces, and prove which tags it accepts.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`blake2/src`](blake2/src) | The code, with its contracts |
| [`blake2/specs`](blake2/specs) | The RFC as a definition, and the words of the contracts |
| [`blake2/lemmas`](blake2/lemmas) | For callers: how long a digest is, and that it consists of bytes |
| [`blake2/proofs`](blake2/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 18,140 cases, and compares each with what the Rust crate 0.11.0 gives. A quarter of them
hash a message at once, for all six lengths of a digest. A quarter hash it three times by the same hasher, in up to
eight random pieces, with copies of the hasher that go on in another way. A quarter use pieces of one length from 1 to
260 bytes. The last quarter compute tags of all six lengths under a random key of 1 to 64 bytes, and check right tags,
tags with one wrong bit, parts of tags and empty ones. The lengths are all from 0 to 700, some around 64 KiB and 1 MiB,
3,000,001 and 200 random ones. The bytes are random, all 0, all 255, all high or counting up.

The same program checks 12 published results: the example of the RFC's appendix A, the self-test of its appendix E,
which is one digest of 48 others, three digests from the Rust crate, and seven of the known answers with a key of
BLAKE2's authors. `bazel test` runs the tests of the compression function that came with evm-rattle, which are those of
EIP-152, and some on the lengths at which a block is full. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-six planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a digit of the initial hash value is wrong
- the first turn of G is by 31
- the last turn of G is by 62
- G takes the first word of the message twice
- two words of a diagonal are swapped
- two words in the last order of the message's words are swapped
- the flag of the last block inverts the wrong word
- the two words of the count change places
- the old hash value isn't added at the end
- the last word of the digest is written over the last but one
- a word is read with its highest byte first
- a digest is the last bytes of the hash value
- the comparison of tags leaves out the first byte
- a hasher does 11 rounds
- every block has the flag of the last one
- the count is that before the block
- each step hashes the first block
- a digit of the parameter block is wrong
- the length of the key isn't in the hash value
- a buffer that just gets full is hashed at once
- a full block at the end of a piece is hashed at once
- bytes that were hashed also count as kept
- the last block doesn't have its flag
- the bytes of the last block aren't counted
- the bytes behind the message in the buffer are hashed
- a clone has an empty buffer
- the length of the digest isn't in the hash value
- `finalize_reset` doesn't reset
- `output_size` is that of BLAKE2b-512
- a key of 64 bytes is counted as none
- the key's block has no zeros behind the key
- a key of 65 bytes is cut and not refused
- a key of 64 bytes is refused
- `verify` accepts wrong tags of the right length, and refuses the right one
- `verify` accepts every tag of a wrong length
- `chain_update` forgets the data

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `blake2` 0.11.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too. All digests and tags have 64 bytes.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| A message of 0 bytes | 247 ns | 224 ns | 215 ns |
| A message of 16 bytes | 241 ns | 228 ns | 227 ns |
| A message of 128 bytes | 257 ns | 232 ns | 227 ns |
| A message of 256 bytes | 427 ns | 432 ns | 424 ns |
| A message of 1,024 bytes | 1,633 ns | 1,603 ns | 1,619 ns |
| A message of 16,384 bytes | 25.6 µs | 25.6 µs | 24.5 µs |
| A message of 1,048,576 bytes | 1.73 ms | 1.63 ms | 1.64 ms |
| `update` with 13 bytes | 29 ns | 26 ns | 26 ns |
| `update` with 100 bytes | 183 ns | 167 ns | 167 ns |
| `finalize_reset` after 20 bytes | 245 ns | 220 ns | 219 ns |
| A tag for 20 bytes, with its key | 511 ns | 439 ns | 434 ns |

For long messages, that is about 0.6 GB/s on both sides. Neither one uses vector instructions by hand.

These are the best of 90 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others used at the same time.
Single runs took up to twice as long, so small differences mean little. `bazel run //bench` and `cargo run --release`
in `bench/rust` time the same source.

## FAQ

### BLAKE2b, BLAKE2s or BLAKE3?

Whichever your format asks for. They are different functions with different digests. This library has BLAKE2b.

### Is a shorter digest the beginning of a longer one?

No. The length goes into the first word of the hash value, so `Blake2b256` and `Blake2b512` have nothing in common.

### Do I need HMAC around it?

No. `Blake2bMac` is the function with a key that BLAKE2 has built in. It isn't HMAC with BLAKE2b, which gives other tags
and which this library doesn't have.

### Can I compare tags with `==`?

As `CtOutput`, yes, or use `verify`. On arrays, `==` stops at the first byte that differs.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `blake2` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //blake2:blake2.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code, and nothing here says how strong BLAKE2b is or how long a call takes. If you think that
you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/blake2-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

blake2-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

**The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7)**, an Ethereum
virtual machine in Rattle by the same author, at commit `bce2977`.

| Files | Compared with evm-rattle |
|:--|:--|
| `blake2/src/compression.rt`, `blake2/proofs/Compression.antt`, `Lists.antt`, `Rotations.antt`, `Rounds.antt` | Unchanged, but for copyright lines and the visibility of the constant `IV` |
| `blake2/specs/Rfc7693.antt` | Was `specs/Lib.antt`. The encoding of Ethereum's contract is gone, and section 3.3 of the RFC is new, which is the hash function itself |
| `blake2/src/bytes.rt`, `blake2/proofs/Bytes.antt` | From `contract.rt` and `Bytes.antt`, changed |
| `blake2/src/tests.rt`, `blake2/src/lib.rt`, `blake2/proofs/Checks.antt`, `Lib.antt`, `Invariants.antt` | Without the parts on Ethereum's contract, and with additions for the hash function |
| All others | New: the hash function with and without a key, its proofs, the example, the tests against the Rust crate, the benchmarks, the pages |

The interface follows [`blake2`](https://github.com/RustCrypto/hashes/tree/master/blake2) and
[`digest`](https://github.com/RustCrypto/traits/tree/master/digest) by the RustCrypto developers, which are under the
MIT or Apache-2.0 license, as you choose. BLAKE2 is by Jean-Philippe Aumasson, Samuel Neves, Zooko Wilcox-O'Hearn and
Christian Winnerlein, and RFC 7693 by Markku-Juhani O. Saarinen and Jean-Philippe Aumasson. None of them has a part in
this library. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
