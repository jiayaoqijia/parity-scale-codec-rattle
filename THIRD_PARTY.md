# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `parity-scale-codec`

By Parity Technologies, under the [Apache-2.0](licenses/parity-scale-codec/LICENSE) license.

| Files | Follow |
|:--|:--|
| `parity_scale_codec/src/encode.rt`, `decode.rt`, `compact.rt` | The names and signatures of its traits, and the encoding of each type, in version 3.8.0 |
| `parity_scale_codec/src/reading.rt` | The order in which it checks the bytes of a compact number, and so which error each input gets |
| `parity_scale_codec/src/error.rt` | The texts of its errors, how a chain of them is shown, and the check of a `Vec` of numbers against the input |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

The definition in `parity_scale_codec/specs/Encoding.antt` follows the description of SCALE in the
[Polkadot documentation](https://docs.polkadot.com/polkadot-protocol/basics/data-encoding/).

## borsh-rattle

By the same author, under the GNU General Public License, version 3, at commit `77bde06`. This library began as a copy
of it, and these are adapted from it:

| Files | What |
|:--|:--|
| `parity_scale_codec/specs/Items.antt`, `specs/Lemmas/Items.antt`, `specs/Lemmas/Numbers.antt` | The words of the contracts, and the lemmas on lists of items and on numbers |
| `parity_scale_codec/src/reading.rt`, `proofs/Reading.antt` | `take_number` and `take_bytes`, with their proofs |
| `parity_scale_codec/proofs/Decoding.antt`, `proofs/Invariants.antt` | The proof of the loop that reads a `Vec` |
| `example`, `tests/oracle`, `tests/vector_test`, `bench` | The frame of the example, the tests and the benchmarks |

borsh-rattle took the shape of its contracts from [alloy-rlp-rattle](https://github.com/jiayaoqijia/alloy-rlp-rattle), by
the same author and under the same license.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
