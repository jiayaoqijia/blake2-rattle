# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`Blake2b` and `Blake2bMac` give the digest that RFC 7693 defines**, as
[`blake2/specs/Rfc7693.antt`](blake2/specs/Rfc7693.antt) writes it down. This holds for the six lengths of a digest that
the library has, every key of 1 to 64 bytes or none, every message of whole bytes, every way to cut it into pieces, and
every order of the calls, with copies and after a reset. The contracts are in
[`blake2/src/digest.rt`](blake2/src/digest.rt), and [`blake2/src/hasher.rt`](blake2/src/hasher.rt) and
[`blake2/src/mac.rt`](blake2/src/mac.rt) say what they mean for BLAKE2b.

**`verify` and `verify_slice` accept the tag of the message and nothing else.** They refuse each part of it.

**`compress` is the RFC's function F** with any number of rounds.

The number of bytes is taken modulo 2^128, which is where the RFC's limit is.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is BLAKE2b secure? | Nothing is claimed. The proofs are about its definition. That a tag is accepted shows that it is `blake2b nn key message`, and not that its sender had the key |
| Does the time depend on secrets? | Nothing is claimed. The source has no branch or table index that depends on the bytes of the key, the message or a tag, but no proof covers that, and rustc can add branches that the source lacks |
| What does `{:?}` print? | Tested to be the same as in the Rust crate. It shows nothing of the key, the message or the tag |
| Does anything of the input stay in memory? | Yes, it may. Nothing is overwritten when a value goes away |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 18,140 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If `Rfc7693.antt` copied the RFC wrongly, the code would compute something else, and the proofs
  would hold. Against that, the proof checker computes three published digests from it, in
  [`blake2/proofs/Checks.antt`](blake2/proofs/Checks.antt), and the vector test compares the code with the Rust crate
  and with published results, among them the RFC's self-test.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
