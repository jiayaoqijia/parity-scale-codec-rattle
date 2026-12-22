// Copyright 2026 The parity-scale-codec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What one line of the test file says. tests/oracle compiles this file too, against the Rust crate, so both programs make
// the same calls.

use parity_scale_codec::{Compact, Decode, DecodeAll, Encode};

pub fn result(kind: u8, input: &[u8]) -> String {
    match kind {
        b'a' => read::<u8>(input),
        b'b' => read::<u16>(input),
        b'c' => read::<u32>(input),
        b'd' => read::<u64>(input),
        b'e' => read::<u128>(input),
        b'f' => read::<Compact<u8>>(input),
        b'g' => read::<i8>(input),
        b'h' => read::<i16>(input),
        b'i' => read::<i32>(input),
        b'j' => read::<i64>(input),
        b'k' => read::<i128>(input),
        b'l' => read::<bool>(input),
        b'm' => read::<String>(input),
        b'n' => read::<Vec<u8>>(input),
        b'o' => read::<Vec<u64>>(input),
        b'p' => read::<Option<u32>>(input),
        b'q' => read::<Result<u16, String>>(input),
        b'r' => read::<(u8, Vec<i32>)>(input),
        b's' => read::<[u8; 32]>(input),
        b't' => read::<[u8; 0]>(input),
        b'u' => read::<Vec<Option<String>>>(input),
        b'v' => read::<Box<i64>>(input),
        b'w' => read::<Vec<Vec<bool>>>(input),
        b'x' => read::<Option<(bool, [u8; 4])>>(input),
        b'y' => read::<(u32, String, i8)>(input),
        b'A' => read::<Compact<u16>>(input),
        b'B' => read::<Compact<u32>>(input),
        b'C' => read::<Compact<u64>>(input),
        b'D' => read::<Compact<u128>>(input),
        b'E' => read::<Vec<Compact<u64>>>(input),
        b'F' => read::<Result<Option<i16>, (bool, u8)>>(input),
        _ => write(input),
    }
}

pub const KINDS: &[u8] = b"abcdefghijklmnopqrstuvwxyABCDEFz";

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::from("x");
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

// A line can't hold a line break or a tab, which the text of a chain of errors has.
fn error(message: String) -> String {
    let mut out = String::new();
    for c in message.chars() {
        out.push(match c {
            '\n' => '/',
            '\t' => '>',
            other => other,
        });
    }
    out
}

/// Reads a value from the front, and as all of the input, and writes it again.
fn read<T: Decode + DecodeAll + Encode>(input: &[u8]) -> String {
    let mut left = input;
    let first = match T::decode(&mut left) {
        Ok(value) => {
            let mut out = vec![1, 2, 3];
            value.encode_to(&mut out);
            format!("{} {}", left.len(), hex(&out))
        }
        Err(why) => error(format!("{}", why)),
    };
    let mut all = input;
    let whole = match T::decode_all(&mut all) {
        Ok(value) => hex(&value.encode()),
        Err(why) => error(format!("{}", why)),
    };
    format!("{}|{}", first, whole)
}

/// Makes values of many types from the input, and writes them.
fn write(input: &[u8]) -> String {
    let mut out: Vec<u8> = Vec::new();
    let mut number: u128 = 0;
    let mut small: Vec<u16> = Vec::new();
    let mut text = String::new();
    let mut flags: Vec<bool> = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let byte = input[i];
        number = number << 8 | byte as u128;
        small.push(number as u16);
        text.push((b'a' + byte % 26) as char);
        flags.push(byte % 3 == 0);
        if i % 5 == 2 {
            number.encode_to(&mut out);
            (number as u64).encode_to(&mut out);
            (number as u32).encode_to(&mut out);
            (number as u16).encode_to(&mut out);
            (number as u8).encode_to(&mut out);
            (number as i128).encode_to(&mut out);
            (number as i64).encode_to(&mut out);
            (number as i32).encode_to(&mut out);
            (number as i16).encode_to(&mut out);
            (number as i8).encode_to(&mut out);
            Compact(number as u64).encode_to(&mut out);
            Compact(number).encode_to(&mut out);
            Compact(number as u32).encode_to(&mut out);
            (byte % 2 == 0).encode_to(&mut out);
            small.encode_to(&mut out);
            text.encode_to(&mut out);
            flags.encode_to(&mut out);
            let maybe: Option<u64> = if byte % 2 == 0 { Some(number as u64) } else { None };
            maybe.encode_to(&mut out);
            let either: Result<String, u8> = if byte % 3 == 0 { Ok(text.clone()) } else { Err(byte) };
            either.encode_to(&mut out);
            (byte, small.clone()).encode_to(&mut out);
            [byte; 5].encode_to(&mut out);
            Box::new(number as i32).encode_to(&mut out);
        }
        i += 1;
    }
    hex(&out)
}
