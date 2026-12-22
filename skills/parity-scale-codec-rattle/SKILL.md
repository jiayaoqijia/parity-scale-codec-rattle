---
name: parity-scale-codec-rattle
description: "Use parity-scale-codec-rattle, SCALE, the codec of Substrate and Polkadot (the crate parity-scale-codec 3.8.0) with proofs for Rattle. Use when Rattle code (.rt files) uses `parity_scale_codec::Encode`, `Decode`, `DecodeAll` or `Compact`, has to read or write SCALE for a Substrate chain, when porting Rust code that uses the `parity-scale-codec` crate, or when a proof has to say what a SCALE encoding is or that each value has only one."
license: GPL-3.0-only
---

# parity-scale-codec-rattle

SCALE with the interface of the Rust crate `parity-scale-codec` 3.8.0. Its contracts are proved: what was written
comes back, only the encoding of a value is accepted, compact numbers only in their shortest form, and an accepted
input is the encoding of the result.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `parity-scale-codec-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/parity-scale-codec-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "parity_scale_codec_rattle")
   local_path_override(module_name = "parity_scale_codec_rattle", path = "../parity-scale-codec-rattle")
   ```

3. Add `"@parity_scale_codec_rattle//parity_scale_codec"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a struct, contracts and their proof. Copy from it, since every build
of the library checks it.

## Call it

```rattle
use parity_scale_codec::{Compact, Decode, DecodeAll, Encode, Error};

let bytes: Vec<u8> = vec![1u64, 300].encode();       // or value.encode_to(&mut out), after what is in `out`
let mut input: &[u8] = &bytes;
let numbers = Vec::<u64>::decode_all(&mut input)?;   // the whole input, with nothing after it

let mut left: &[u8] = &bytes;
let first = Vec::<u64>::decode(&mut left)?;          // the value that comes first; `left` moves past it
let small = Compact(1_000u32).encode();              // [0xa1, 0x0f]
```

- Types: `u8` to `u128`, `i8` to `i128`, `bool`, `()`, `String`, `Vec<T>`, `Option<T>`, `Result<T, E>`, `[u8; N]`,
  `Box<T>`, `(A, B)`, `(A, B, C)`, and `Compact<T>` of `u8` to `u128`.
- `encode_to` writes to a `Vec<u8>`, and not to any `Output`. `decode` takes a `&mut &[u8]`.
- `Decode` extends `Encode`, so a type that is read has to be writable too. `DecodeAll` needs an empty `impl` per type.
- There are no derive macros. For a struct, write the impls by hand, as in the example: the fields one after the other.
  `Decode` also needs `fn number_size() -> usize { 0 }`.
- Floats, maps and sets, `Compact` of other types, `OptionBool`, `MaxEncodedLen`, the depth limit and bit vectors are
  missing.
- Limit the length of an input from the network. A length of up to 2³² − 1 items is read before the items are.

## Prove with it

`Rattle.parity_scale_codec.specs` has the words:

| Word | Meaning |
|:--|:--|
| `number size n` | `n` in `size` bytes, the lowest first |
| `compact n` | `n` as a compact number, in its shortest form |
| `sequence encoding items`, `string bytes` | The length as a compact number, then the items or the bytes |
| `option`, `result`, `boolean` | A byte of 0 or 1, then the value |
| `Countable`, `All`, `Maybe`, `Either`, `AreBytes` | Which values `fit` a type |
| `Reads`, `Only`, `None_fits` | What an accepted and a refused input are, in the contract of `decode` |

| After | The fact is |
|:--|:--|
| `value.encode()` gives `bytes` | `bytes ≡ T-Encode.encoding value`, such as `number 8 300` |
| `u64::decode_all(&mut input)` gives `Ok it` | `input.old.now ≡ number 8 it`, and no other number has these bytes |
| `u64::decode_all(&mut input)` gives an error | `input.old.now` is the encoding of no number below `2 ^ 64` |

A contract for a round trip, which the example proves in a few lines:

```rattle
#[total]
pub fn there_and_back(numbers: &Vec<u64>) -> Result<Vec<u64>, Error>
    requires { length numbers.now < 2 ^ 32 }
    ensures { result ≡ Ok numbers.now }
{
    let bytes = numbers.encode();
    let mut input: &[u8] = &bytes;
    Vec::<u64>::decode_all(&mut input)
}
```

For a type of your own, the impls name its encoding and its values, from functions in your `specs/Lib.antt`:

```rattle
impl Encode for Transfer {
    ghost encoding = { specs.encoding };
    // fn encode_to: the fields one after the other
}

impl Decode for Transfer {
    ghost fits = { specs.Fits };
    // fn decode: the fields in the same order; fn number_size() -> usize { 0 }
}
```

The default tactic, as in [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt), proves the impls of a struct of
three fields by itself. With more fields it may stop at its limit; then answer the goals that it lists, or group fields
into a tuple.

An error's text isn't in the contracts, so no proof can use it.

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
