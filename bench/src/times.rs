// Copyright 2026 The parity-scale-codec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `parity-scale-codec`, with which it compares: see README.md.

use parity_scale_codec::{Compact, Decode, DecodeAll, Encode};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 25;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<28} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn numbers(len: usize) -> Vec<u64> {
    let mut state: u64 = 20261223;
    let mut all: Vec<u64> = Vec::new();
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        all.push(state >> (state % 60));
    }
    all
}

fn words(len: usize) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut i = 0;
    while i < len {
        let mut word = String::new();
        let mut j = 0;
        while j < 3 + i % 20 {
            word.push((b'a' + ((i * 7 + j) % 26) as u8) as char);
            j += 1;
        }
        all.push(word);
        i += 1;
    }
    all
}

/// Times writing and reading a value, `rounds` times in each run.
fn both<T: Decode + DecodeAll + Encode>(name: &str, value: &T, rounds: usize) {
    let mut best = u64::MAX;
    let mut size = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let bytes = black_box(value).encode();
            size = bytes.len();
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(&format!("{} encode", name), best, rounds);
    let bytes = value.encode();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let mut input: &[u8] = black_box(&bytes);
            let back = T::decode_all(&mut input);
            black_box(&back);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(&format!("{} decode_all", name), best, rounds);
    let mut good = false;
    let mut input: &[u8] = &bytes;
    if let Ok(back) = T::decode_all(&mut input) {
        good = back.encode() == bytes && size == bytes.len();
    }
    if !good {
        println!("{}: the value didn't come back", name);
    }
}

pub fn all() {
    both("u64", &0x0123_4567_89ab_cdefu64, 1000000);
    both("Vec<u64> of 1000", &numbers(1000), 2000);
    let bytes: Vec<u8> = numbers(8192).iter().map(|n| *n as u8).collect();
    both("Vec<u8> of 8 KiB", &bytes, 2000);
    both("Vec<String> of 1000", &words(1000), 1000);
    let pairs: Vec<(u32, Option<i64>)> =
        numbers(1000).iter().map(|n| (*n as u32, if n % 3 == 0 { None } else { Some(*n as i64) })).collect();
    both("Vec<(u32, Option<i64>)>", &pairs, 2000);
    let compacts: Vec<Compact<u64>> = numbers(1000).iter().map(|n| Compact(*n)).collect();
    both("Vec<Compact<u64>> of 1000", &compacts, 2000);
}
