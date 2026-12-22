// Copyright 2026 The parity-scale-codec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `parity-scale-codec` 3.8.0 gives.
//!
//! A line is `KIND INPUT RESULT`. KIND is a letter, which says what `cases.rs` does with the bytes INPUT, in hexadecimal
//! after an `x`. RESULT is the text that it gives.
//!
//! The inputs are short runs of bytes, encodings of random values of each type, and such encodings with a mistake: cut
//! off, with a byte changed, put in or taken out, or with something after them.

#[path = "../../vector_test/src/cases.rs"]
mod cases;

use parity_scale_codec::{Compact, Encode};
use std::io::Write;

/// SplitMix64
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: u64) -> usize {
        (self.next() % limit) as usize
    }

    fn wide(&mut self) -> u128 {
        let bits = self.below(129) as u32;
        let number = (self.next() as u128) << 64 | self.next() as u128;
        number.checked_shr(128 - bits).unwrap_or(0)
    }

    fn length(&mut self) -> usize {
        match self.below(6) {
            0 => 0,
            1 | 2 => self.below(5),
            3 => self.below(40),
            _ => self.below(300),
        }
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn text(&mut self) -> String {
        let len = self.length();
        (0..len).map(|_| match self.below(10) {
            0 => 'é',
            1 => '漢',
            2 => '🦀',
            _ => (b' ' + self.below(90) as u8) as char,
        }).collect()
    }
}

/// The encoding of a random value of the kind's type
fn sample(kind: u8, random: &mut Random) -> Vec<u8> {
    let n = random.wide();
    let r = random;
    match kind {
        b'a' => (n as u8).encode(),
        b'b' => (n as u16).encode(),
        b'c' => (n as u32).encode(),
        b'd' => (n as u64).encode(),
        b'e' => n.encode(),
        b'f' => Compact(n as u8).encode(),
        b'g' => (n as i8).encode(),
        b'h' => (n as i16).encode(),
        b'i' => (n as i32).encode(),
        b'j' => (n as i64).encode(),
        b'k' => (n as i128).encode(),
        b'l' => (n % 2 == 0).encode(),
        b'm' => r.text().encode(),
        b'n' => { let len = r.length(); r.bytes(len).encode() }
        b'o' => { let len = r.length() % 20; (0..len).map(|_| r.wide() as u64).collect::<Vec<u64>>().encode() }
        b'p' => (if n % 3 == 0 { None } else { Some(n as u32) }).encode(),
        b'q' => (if n % 2 == 0 { Ok::<u16, String>(n as u16) } else { Err(r.text()) }).encode(),
        b'r' => { let len = r.length() % 10; (n as u8, (0..len).map(|_| r.wide() as i32).collect::<Vec<i32>>()).encode() }
        b's' => { let mut a = [0u8; 32]; a.copy_from_slice(&r.bytes(32)); a.encode() }
        b't' => [0u8; 0].encode(),
        b'u' => {
            let len = r.length() % 6;
            (0..len).map(|_| if r.below(3) == 0 { None } else { Some(r.text()) }).collect::<Vec<Option<String>>>().encode()
        }
        b'v' => Box::new(n as i64).encode(),
        b'w' => {
            let len = r.length() % 5;
            (0..len).map(|_| { let m = r.length() % 7; (0..m).map(|_| r.below(2) == 0).collect() }).collect::<Vec<Vec<bool>>>().encode()
        }
        b'x' => {
            let mut a = [0u8; 4];
            a.copy_from_slice(&r.bytes(4));
            (if n % 4 == 0 { None } else { Some((n % 2 == 0, a)) }).encode()
        }
        b'y' => (n as u32, r.text(), (n >> 40) as i8).encode(),
        b'A' => Compact(n as u16).encode(),
        b'B' => Compact(n as u32).encode(),
        b'C' => Compact(n as u64).encode(),
        b'D' => Compact(n).encode(),
        b'E' => { let len = r.length() % 12; (0..len).map(|_| Compact(r.wide() as u64)).collect::<Vec<Compact<u64>>>().encode() }
        b'F' => match n % 4 {
            0 => Ok::<Option<i16>, (bool, u8)>(None).encode(),
            1 => Ok::<Option<i16>, (bool, u8)>(Some(n as i16)).encode(),
            _ => Err::<Option<i16>, (bool, u8)>((n % 3 == 0, n as u8)).encode(),
        },
        _ => { let len = r.length(); r.bytes(len) }
    }
}


fn inputs(kind: u8, random: &mut Random) -> Vec<Vec<u8>> {
    let mut all = vec![vec![]];
    for first in 0..=255u8 {
        if random.below(4) == 0 {
            all.push(vec![first]);
            all.push(vec![first, random.next() as u8]);
            let more = random.below(40);
            let mut input = vec![first];
            input.extend_from_slice(&random.bytes(more));
            all.push(input);
        }
    }
    for _ in 0..600 {
        let mut input = sample(kind, random);
        all.push(input.clone());
        if input.is_empty() {
            continue;
        }
        let at = random.below(input.len() as u64);
        match random.below(6) {
            0 => input.truncate(at),
            1 => input[at] = random.next() as u8,
            2 => input[at] ^= 1 << random.below(8),
            3 => input.insert(at, random.next() as u8),
            4 => {
                input.remove(at);
            }
            _ => input.push(random.next() as u8),
        }
        all.push(input);
    }
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261223 };
    let mut lines = 0;
    for &kind in cases::KINDS {
        for input in inputs(kind, &mut random) {
            write!(out, "{} x", kind as char).unwrap();
            for byte in &input {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out, " {}", cases::result(kind, &input)).unwrap();
            lines += 1;
        }
    }
    println!("{lines} cases");
}
