---
name: blake2-rattle
description: "Use blake2-rattle, BLAKE2b with and without a key (the crate blake2 0.11.0) with proofs for Rattle. Use when Rattle code (.rt files) uses `blake2::Blake2b512`, `Blake2b256` or `Blake2bMac`, needs a fast hash or a message authentication code, when porting Rust code that uses the `blake2` crate, or when a proof has to say what such a digest or tag is."
license: GPL-3.0-only
---

# blake2-rattle

BLAKE2b with the interface of the Rust crate `blake2` 0.11.0. Its contracts are proved from RFC 7693, so your proofs can
build on them.

**Know what is missing:** BLAKE2s, salts and personalization, HMAC, and lengths other than 16, 20, 28, 32, 48 and 64
bytes. The proofs say nothing about how strong BLAKE2b is, and nothing about timing. Keys stay in memory.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `blake2-rattle`. If there is none, clone `https://github.com/jiayaoqijia/blake2-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "blake2_rattle")
   local_path_override(module_name = "blake2_rattle", path = "../blake2-rattle")
   ```

3. Add `"@blake2_rattle//blake2"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use blake2::digest::{KeyInit, Mac};
use blake2::{Blake2b256, Blake2bMac, Digest};

let at_once: [u8; 32] = Blake2b256::digest(b"abc");

let mut hasher = Blake2b256::new();   // or Blake2b256::new_with_prefix("a")
hasher.update("a");                   // &str, &[u8], arrays, Vec<u8>, String and references to them
hasher.update(b"bc");
assert!(hasher.finalize() == at_once);   // finalize_reset keeps the hasher for the next message

let mac = Blake2bMac::<32>::new_from_slice(b"a key of 1 to 64 bytes").unwrap().chain_update(b"abc");
let tag: [u8; 32] = mac.clone().finalize().into_bytes();
assert!(mac.verify_slice(&tag).is_ok());
```

- **The traits have to be in scope:** `Digest` for hashing, `KeyInit` and `Mac` for tags, as in the crate.
- **How the message is cut doesn't matter**, only its bytes.
- **Lengths are numbers**: `Blake2b<48>`, and not `Blake2b<U48>` as in the crate. A digest is a `[u8; N]`.
- **An empty key is an error.** The crate takes it, and gives a digest that the RFC doesn't define.
- **Check tags with `verify` or `verify_slice`**, and not with `==` on arrays, which stops at the first difference.
- `Digest::update` takes a value or a reference, `Mac::update` only a `&[u8]`.

## Prove with it

A contract sees a hasher by the key and the message that it has got. `Rattle.blake2.specs` has the words:

| Word | Meaning |
|:--|:--|
| `after nn key message` | The hasher for `nn` bytes after these, in whatever pieces they came. No key is `[]` |
| `blake2b nn key message` | The digest or the tag, as a list of `nn` bytes |
| `F`, `G`, `keyed`, `hashed` | The parts of the definition, in `Rattle.blake2.specs.Rfc7693` |

| After | The fact is |
|:--|:--|
| `Blake2b256::new()`, `hasher.reset()` | The hasher is `after 32 [] []` |
| `hasher.update(bytes)` | If it was `after 32 [] message`, it is `after 32 [] (message ++ bytes.now)` |
| `hasher.finalize()` | If it was `after 32 [] message`, `result ≡ blake2b 32 [] message` |
| `Blake2b256::digest(bytes)` | `result ≡ blake2b 32 [] bytes.now` |
| `Blake2bMac::<32>::new_from_slice(key)` | `Ok` of `after 32 key.now []` for 1 to 64 bytes, and an error otherwise |
| `mac.verify_slice(tag)` | `(result ≡ Ok tt) ↔ (tag.now ≡ blake2b 32 key message)` |

So a function that checks a tag has a contract such as this one:

```rattle
ghost { from Rattle.blake2.specs use blake2b };

#[total]
pub fn open(key: &[u8; 32], message: &[u8], tag: &[u8]) -> bool
    ensures { (result ≡ true) ↔ (tag.now ≡ blake2b 32 key.now message.now) }
{
    match Blake2bMac::<32>::new_from_slice(key) {
        Ok(mac) => mac.chain_update(message).verify_slice(tag).is_ok(),
        Err(_) => false,
    }
}
```

The standard library's own tactic proves it. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the lines
that name it:

```antt
from Rattle.core.specs.Lemmas.Auto use auto

pub ruleset default_tactic = (auto)
```

For a loop that hashes many pieces, let the invariant say `hasher ≡ after 32 []` of the bytes so far.
`Rattle.blake2.specs.Lemmas.Digest` has `length-blake2b`, that a digest has `nn` bytes.

Nothing here gives `a ≡ b` from equal digests, and no proof can. Nor does a tag that is accepted prove who sent it.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
