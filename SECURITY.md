# Security

BLAKE2b is a hash function, and with a key a message authentication code. The proofs say that the code computes it, and
nothing about how strong it is or how long a call takes.

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/blake2-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or that RFC 7693 doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The proofs say nothing about time, memory use or timing attacks. The compiler behind Rattle, rustc, can add branches
  that the source lacks.
- Bytes of the input stay in memory after a value goes away.
- A program can end because it has no stack or heap left.
- Collisions of BLAKE2b, or the time that it takes to find one.

For the Rust crate `blake2`, [RustSec](https://rustsec.org) lists one advisory (looked up on 2026-12-21):
[RUSTSEC-2019-0019](https://rustsec.org/advisories/RUSTSEC-2019-0019.html). Before version 0.8.1 the crate gave HMAC a
wrong block size, so that HMAC with BLAKE2 gave wrong tags. This library has no HMAC and tells nobody a block size, so
the bug has no counterpart here.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
