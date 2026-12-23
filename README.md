<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">parity-scale-codec-rattle</h1>

<p align="center">
  <strong>SCALE, the codec of Substrate and Polkadot, where each value has one encoding, and the proofs say so</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/paritytech/parity-scale-codec"><code>parity-scale-codec</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20parity--scale--codec%203.8.0-43%2C959%20cases-blue" alt="tested against parity-scale-codec 3.8.0: 43,959 cases" /></a>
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
> - **Tested and not proved:** which `Error` a refused input gets, and its text. That it is refused is proved.
> - **Missing:** the derive macros, floats, maps and sets, `Compact` of other types than `u8` to `u128`, and some of the
>   crate's other types. [The list](#what-is-missing).
> - **An input can make a program use memory and time.** A length of up to 2³² − 1 items is read before the items are.
>   Limit the length of what you decode.

SCALE writes a value as the values that it is made of, one after the other: numbers in all their bytes with the lowest
first, a compact number before each collection, and a byte before each choice. A compact number takes one, two or four
bytes when it is small, and otherwise a byte that counts the bytes that follow. Substrate and Polkadot keep their
transactions, their storage and their messages in it, and sign and hash it. Two encodings of one value, or a reader that
takes bytes that no writer makes, would let one message mean two things. This library reads and writes SCALE with the
traits `Encode`, `Decode` and `DecodeAll` of the Rust crate, and proves for every type that it has that the bytes and
the values match one to one. For a compact number, that means that only its shortest form is read.

```rust
use parity_scale_codec::{Compact, Decode, DecodeAll, Encode};

let bytes = vec![1u32, 2, 3].encode();
assert!(bytes == [12, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);

let mut input: &[u8] = &bytes;
let numbers = Vec::<u32>::decode_all(&mut input)?;
assert!(numbers == [1, 2, 3]);

// 1 written in two bytes isn't its shortest form, and is refused.
let mut input: &[u8] = &[5, 0];
assert!(Compact::<u32>::decode_all(&mut input).is_err());
```

| Claim | Basis |
|:--|:--|
| What was written comes back when it is read | **Proved**, for every value of every type here |
| Only the encoding of a value is accepted, and an accepted input is the encoding of the result | **Proved**, for every input |
| A compact number is written in its shortest form, and no other form is read | **Proved**, for every number |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results and error messages as the Rust crate, in 43,959 cases | **Tested** |
| It takes between 0.5 and 16 times as long as the Rust crate, depending on what is read or written. Other numbers than bytes in a `Vec` are much slower | **Measured**, on one machine |

**Related work.** Neither Rattle's library nor [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36)
has SCALE. [borsh-rattle](https://github.com/jiayaoqijia/borsh-rattle), by the same author, does the same for Borsh,
and this library began as a copy of it.

## Features

- **The interface of `parity-scale-codec` 3.8.0**: `Encode`, `Decode`, `DecodeAll`, `Compact` and `Error`, with the same
  names, and the crate's error messages, chained as the crate chains them.
- **For every integer type but `usize` and `isize`, `bool`, `()`, `String`, `Vec<T>`, `Option<T>`, `Result<T, E>`,
  `[u8; N]`, `Box<T>`, tuples of two and three values, and `Compact` of `u8` to `u128`**, of any of these, also nested.
- **Open to your types.** An `impl` says what the encoding is, and the contracts for collections and `decode_all` then
  hold for the new type. The [example](example/src/main.rt) has one, as `#[derive]` would write it.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then this block checks every proof, and runs the example, the tests and the benchmarks:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/parity-scale-codec-rattle.git
cd parity-scale-codec-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "parity_scale_codec_rattle")
local_path_override(module_name = "parity_scale_codec_rattle", path = "../parity-scale-codec-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@parity_scale_codec_rattle//parity_scale_codec",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of SCALE on lists of bytes,
[`parity_scale_codec/specs/Encoding.antt`](parity_scale_codec/specs/Encoding.antt), which follows the description in the [Polkadot documentation](https://docs.polkadot.com/polkadot-protocol/basics/data-encoding/).
This is most of it:

```
number size n = little_endian size n

compact n =
  cond (ltb n (2 ^ 6)) (number 1 (4 * n))
    (cond (ltb n (2 ^ 14)) (number 2 (4 * n + 1))
      (cond (ltb n (2 ^ 30)) (number 4 (4 * n + 2))
        ((4 * (width n - 4) + 3) ∷ number (width n) n)))

sequence encoding items = compact (length items) ++ all_of encoding items

string bytes = compact (length bytes) ++ bytes

option encoding None = [ 0 ]
option encoding (Some it) = 1 ∷ encoding it
```

`width n` is the fewest bytes, from 4 on, that hold `n`. `all_of` puts the encodings of the items one after the other.
A signed number is written as the unsigned one with the same bits, a `bool` as 0 or 1, and a `Result` like an `Option`,
with 0 for `Ok`. [`Items.antt`](parity_scale_codec/specs/Items.antt) says what it means to read a value, and which
values each type has.

```mermaid
flowchart LR
    src["<b>parity_scale_codec/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>parity_scale_codec/specs</b><br/>SCALE as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>parity_scale_codec/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Each type says what the `encoding` of a value is, and which values it `fits`: a `u8` is a number below 256, a `String`
is UTF-8, and a collection has fewer than 2³² items, since its length is read as a `Compact<u32>`.

| Function | Promise |
|:--|:--|
| `Encode::encode_to` | It wrote the value's `encoding`, after what was there |
| `Encode::encode` | The same, with the bytes as its result |
| `Decode::decode` gives a value | The value fits, the input was its `encoding` and then what is left, and no other value has an encoding with which the input begins |
| `Decode::decode` gives an error | The input begins with the encoding of no value of the type |
| `DecodeAll::decode_all` | The same for the whole input |

So a `bool` of 2, an `Option` that starts with 2, a compact number in more bytes than it needs or too large for its
type, a length that goes past the input, a `String` that isn't UTF-8 and a byte after the value in `decode_all` all get
an error, since none of them is the beginning of an encoding. Writing and reading give the value back, since an error
or another value would contradict the contracts. The [example](example/src/main.rt) has that as a contract of its own,
`result ≡ Ok numbers.now`.

RustSec has no advisory for `parity-scale-codec`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the specification, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about which error comes back**, only that one does. They say nothing about time either, and a
program can still end because it has no stack or heap left. A `Vec` that can't grow ends the program too.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 591 | 162 | 687 |

The tactic proved most impls by itself, and most of the reader of compact numbers. The work went into the lemmas on
compact numbers: that the width a writer finds is the fewest bytes, that a first byte says how long the number is, and
so that the front of an input is the compact form of at most one number. The loop that reads a `Vec` came from
borsh-rattle with its proof, with a compact length in place of four bytes.

## Design

```mermaid
flowchart LR
    value["a value"] --> enc["<b>encode_to</b><br/>by its type"]
    enc --> bytes["bytes"]
    bytes --> compact["<b>take_compact</b><br/>a compact number"]
    bytes --> take["<b>take_number</b><br/>a fixed count of bytes"]
    compact -- "a length" --> items["<b>Vec, String</b><br/>that many items"]
    take -- "a tag" --> choice["<b>Option, Result, bool</b><br/>0 or 1 only"]
    take -- "a number" --> again["the same value"]
    compact -- "a number" --> again
    choice --> again
    items --> again
    compact -- "not its shortest form" --> error["Error"]
    take -- "too short" --> error
    choice -- "anything else" --> error
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class enc,take,compact,choice,items step
    class again done
    class error bad
```

[`reading.rt`](parity_scale_codec/src/reading.rt) has the three readers on which all others rest: `take_number` takes up
to 16 bytes as a number, `take_bytes` takes a slice, and `take_compact` reads a compact number of a type of a given
size, in the order of checks of the crate, so that each input gets the crate's error. Their contracts say that no other
number or slice could have been in front. [`encode.rt`](parity_scale_codec/src/encode.rt),
[`decode.rt`](parity_scale_codec/src/decode.rt) and [`compact.rt`](parity_scale_codec/src/compact.rt) have one `impl`
per type. A number is written with `to_le_bytes`, and read one byte at a time. A `Vec` of numbers first checks that the
input is long enough for all of them, as the crate does. A `Vec<u8>` is then copied in one go, as in the crate: the trait
methods `decode_bytes` and `encode_items` read and write all the items of a `Vec`, one at a time unless a type says
otherwise, and `u8` takes them as one slice. Their contracts are those of the loop, so a `Vec` of any type has the same
proof.

## API

| Part | Available |
|:--|:--|
| `Encode` | `encode_to`, `encode`, `encoded_size`, for `u8` to `u128`, `i8` to `i128`, `bool`, `()`, `String`, `Vec<T>`, `Option<T>`, `Result<T, E>`, `[u8; N]`, `Box<T>`, `(A, B)`, `(A, B, C)`, `Compact<u8>` to `Compact<u128>` |
| `Decode` | `decode`, for the same types |
| `DecodeAll` | `decode_all`, for the same types but `()` |
| `Compact<T>` | The wrapper, with its field `0` |
| `Error` | `new`, `chain`, and `Display` with the crate's text, also of a chain |

### What is missing

- The derive macros. Write the `impl` by hand, as the example does: the fields, one after the other, and for an enum a
  byte for the variant first.
- `usize`, `isize`, `f32`, `f64`, the `NonZero` integers, `char`, `&str` and slices as values to write, `[T; N]` for
  other types than `u8`, tuples of more than three values, `OptionBool`, `Compact` of other types, and `CompactAs`.
- `BTreeMap`, `BTreeSet`, `VecDeque`, `LinkedList`, `BinaryHeap`, `Rc`, `Arc`, `Cow`, `PhantomData`, `Duration`,
  `Range`, bit vectors and the types of other crates.
- `Input` and `Output` as traits, `decode_with_depth_limit`, `DecodeLength`, `EncodeAppend`, `EncodeLike`,
  `MaxEncodedLen`, `DecodeWithMemTracking`, `size_hint`, `using_encoded`, `encode_to` into other outputs, and
  `decode_from_bytes`.
- A `no_std` build, and a build without the feature `chain-error`.

### What differs

- `encode_to` writes to a `Vec<u8>`, and not to any `Output`. `decode` takes a `&mut &[u8]`, and not any `Input`.
- `Decode` extends `Encode` here, since its contract speaks of the encoding, and has two more methods: `number_size`,
  which tells a `Vec` whether its items are numbers, and `decode_bytes`, which reads them all, as the crate's
  `decode_vec_with_len` does by the type's `TYPE_INFO`. `Encode` has `encode_items` for the same. In the crate the two traits are apart. `DecodeAll` needs an empty
  `impl` for each type, where the crate has one for all.
- A collection of 2³² items or more is written with its true length, where the crate panics. No such collection is
  read back.
- The errors keep their texts as `&'static str`.
- The derives of the crate's `Error` are kept, but `Error` has no `std::error::Error` here.

## Use it with an AI model

[`skills/parity-scale-codec-rattle`](skills/parity-scale-codec-rattle/SKILL.md) is a skill for Claude Code and other
tools that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what
each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/parity-scale-codec-rattle
/plugin install parity-scale-codec-rattle@parity-scale-codec-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/parity-scale-codec-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a struct for a vote with an account, a compact number and an optional text, write it as SCALE, and prove that a
> read one has these bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`parity_scale_codec/src`](parity_scale_codec/src) | The code, with its contracts |
| [`parity_scale_codec/specs`](parity_scale_codec/specs) | SCALE as a definition, the words of the contracts, and lemmas |
| [`parity_scale_codec/proofs`](parity_scale_codec/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 43,959 cases, and compares each with what the Rust crate 3.8.0 gives: what is left of
the input, the value written again, and the error with its text, also of a chain of errors. It reads each input as one
of 30 types, from `u8` and `Compact<u8>` to `Vec<Compact<u64>>`, `Option<(bool, [u8; 4])>` and
`Result<Option<i16>, (bool, u8)>`, and it writes values of 23 types that it makes from the input. For each type the
inputs are short runs of random bytes, 600 encodings of random values, and those with a mistake: cut off, with a byte
changed, put in or taken out, or with a byte after them. The texts have letters of two and three bytes, and emoji. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>28 planted bugs, and the build refused each</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Function | Bug | Open goal |
|:--|:--|:--|
| `take_compact` | Takes 63 in two bytes | `found` |
| `take_compact` | Takes a number below 2³⁰ after the byte for four more | A step of the proof |
| `take_compact` | Reads one byte more than the type has | `take_number`'s `requires`, and a step over a value |
| `put_compact` | Writes 64 in one byte | `returns`, and a cast |
| `put_compact` | Stops at 15 bytes | A step of the proof |
| `put_compact` | Counts one byte more in the prefix | A step of the proof |
| `decode` for `Compact<u8>` | Reads any `u128` | A cast |
| `encode_to` for `Option` | Writes `None` as 2 | `returns` |
| `encode_to` for `Result` | Writes `Err` with the tag of `Ok` | `returns` |
| `encode_to` for `String` | Writes half the length | `returns` |
| `decode` for `bool` | Reads 1 as `false` | `returns` |
| `decode` for `Option` | Takes any tag above 0 as `Some` | `returns` |
| `decode` for `Vec` | Refuses a `Vec` of numbers that just fits | A step over a value |
| `decode` for `Vec` | Reads one item too few | A step over a value |
| `take_length` | Reads lengths of eight bytes | `found` |
| `decode` for `u8` to `u128` | Halves the number | `returns` |
| `decode_all` | Allows one byte after the value | `missing`, `found` |
| `decode` for `String` | Takes one byte fewer when the length is odd | `returns` |
| `decode_bytes` for `u8` | Takes one byte fewer | A cast, and a step over a value |
| `decode_bytes` for `u8` | Gives an empty `Vec` when the input is short | `missing` |
| `decode_bytes` for `u8` | Drops the first byte | An index, and a step over a value |
| `decode_bytes`, for other types | Refuses every input | `missing` |
| `decode` for `Vec` | Reads one item more in one go | `returns` |
| `decode` for `Vec` | Reads half the items in one go | `returns` |
| `decode` for `Vec` | Gives an empty `Vec` after reading in one go | `returns` |
| `number_size` for `u8` | Says 2 | `returns` |
| `encode_items`, for other types | Writes each item twice | The loop's invariant |
| `encode_to` for `Vec` | Leaves out the items | `returns` |

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `parity-scale-codec` 3.8.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2,
and the last column lets Rust do that too.

| Case | This port | Rust | Rust, AVX2 |
|:--|--:|--:|--:|
| `u64`, `encode` | 17.3 ns | 16.6 ns | 16.8 ns |
| `u64`, `decode_all` | 3.4 ns | 1.9 ns | 1.9 ns |
| `Vec<u64>` of 1000, `encode` | 2.55 µs | 0.16 µs | 0.16 µs |
| `Vec<u64>` of 1000, `decode_all` | 2.23 µs | 0.16 µs | 0.16 µs |
| `Vec<u8>` of 8 KiB, `encode` | 0.25 µs | 0.16 µs | 0.16 µs |
| `Vec<u8>` of 8 KiB, `decode_all` | 0.14 µs | 0.15 µs | 0.15 µs |
| `Vec<String>` of 1000, `encode` | 7.42 µs | 6.71 µs | 8.12 µs |
| `Vec<String>` of 1000, `decode_all` | 34.9 µs | 67.5 µs | 69.3 µs |
| `Vec<(u32, Option<i64>)>` of 1000, `encode` | 5.89 µs | 2.87 µs | 2.87 µs |
| `Vec<(u32, Option<i64>)>` of 1000, `decode_all` | 4.74 µs | 5.25 µs | 5.27 µs |
| `Vec<Compact<u64>>` of 1000, `encode` | 18.8 µs | 5.82 µs | 6.31 µs |
| `Vec<Compact<u64>>` of 1000, `decode_all` | 11.5 µs | 11.3 µs | 10.4 µs |

The best of three runs, on one x86-64 machine with AVX2, with the commands of the [quickstart](#quickstart). Each run
checks that each value comes back. The crate copies a `Vec` of numbers as one block of memory. Here only a `Vec<u8>`
is, and each other number is written and read on its own, through the trait. Between runs of one build, the times of
one case differ by about 2%. Between builds they differ more: the code before the fast path for `Vec<u8>`, built
again, took from 1 to 1.8 times as long as it first had.

## FAQ

### What does "one encoding" mean here?

That each value is written in one way, and that a reader takes nothing else. SCALE has one choice in it: a compact
number could be written in more bytes than it needs. Its rules forbid that, so a reader has to refuse it, and also a
tag of 2, a `bool` of 2, bytes that end too early and, for a whole message, bytes after it. If it didn't, one
transaction could have two hashes.

### How do I prove something about my own struct?

Write `impl Encode` with a `ghost encoding`, such as the encodings of its fields one after the other, and `impl Decode`
with a `ghost fits` that says which values the fields have. The proof checker then compares your code with them. The
[example](example/src/main.rt) does this for a struct with three fields, and the tactic proved it without help.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `parity-scale-codec` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //parity_scale_codec:parity_scale_codec.dev` is faster than a
build and lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/parity-scale-codec-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

parity-scale-codec-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use,
study, change and share it. If you distribute a program that contains it, that program has to be under a compatible
license, with its source.

The interface follows [`parity-scale-codec`](https://github.com/paritytech/parity-scale-codec) by Parity Technologies,
which is under the Apache-2.0 license. None of them has a part in this library. The shape of the traits, of their
contracts and of the tests comes from [borsh-rattle](https://github.com/jiayaoqijia/borsh-rattle), by the same author.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
