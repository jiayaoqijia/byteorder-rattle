// Copyright 2026 The byteorder-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.
//
// A panic can't be caught here. So for each case this first works out whether the contracts of this library allow a
// panic, which must be so exactly when the Rust crate panicked. Only then, and only if it didn't, does it call the
// library and compare the bytes.

mod cases;

use byteorder::{BigEndian, LittleEndian, NativeEndian, NetworkEndian};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

// The bytes of a type, for the kinds that take one of fourteen.
fn size(kind: usize) -> usize {
    match kind {
        0 | 1 => 2,
        2 | 3 => 3,
        4 | 5 | 12 => 4,
        6 | 7 => 6,
        8 | 9 | 13 => 8,
        _ => 16,
    }
}

// The bytes of a number in a slice, for the kinds that take one of ten.
fn width(kind: usize) -> usize {
    match kind {
        0 | 1 => 2,
        2 | 3 | 8 => 4,
        4 | 5 | 9 => 8,
        _ => 16,
    }
}

// Whether a number has more bytes than `count`.
fn needs_more(n: u128, count: usize) -> bool {
    count < 16 && (n >> (8 * count as u32)) != 0
}

// Whether any of the numbers that a writer gets has more bytes than `count`. `mask` cuts each to its type first.
fn any_needs_more(input: &[u8], mask: u128, count: usize) -> bool {
    let mut i = 0;
    while i + 16 <= input.len() {
        if needs_more(cases::low(&input[i..i + 16]) & mask, count) {
            return true;
        }
        i += 16;
    }
    false
}

const U32: u128 = 0xffff_ffff;
const U64: u128 = 0xffff_ffff_ffff_ffff;

// What the contracts say: whether this case panics.
fn panics(op: usize, nbytes: usize, input: &[u8]) -> bool {
    if op < 14 {
        return input.len() < size(op);
    }
    if op >= 20 && op < 34 {
        let n = cases::low(&input[..16]);
        let room = input.len() - 16;
        return room < size(op - 20) || op == 22 && needs_more(n & U32, 3) || op == 26 && needs_more(n & U64, 6);
    }
    if op >= 40 && op < 44 {
        let most = if op < 42 { 8 } else { 16 };
        return nbytes < 1 || nbytes > most || input.len() < nbytes;
    }
    if op >= 50 && op < 54 {
        let n = cases::low(&input[..16]);
        let room = input.len() - 16;
        let most = if op < 52 { 8 } else { 16 };
        if nbytes < 1 || nbytes > most || room < nbytes {
            return true;
        }
        return op == 50 && needs_more(n & U64, nbytes) || op == 52 && needs_more(n, nbytes);
    }
    if op >= 60 && op < 70 {
        return input.len() != width(op - 60) * nbytes;
    }
    if op >= 80 && op < 90 {
        return nbytes != input.len();
    }
    if op == 90 {
        return nbytes != input.len();
    }
    if op >= 140 && op < 144 {
        let most = if op < 142 { 8 } else { 16 };
        return nbytes < 1 || nbytes > most;
    }
    if op == 154 {
        return any_needs_more(input, U32, 3);
    }
    if op == 158 {
        return any_needs_more(input, U64, 6);
    }
    if op >= 170 && input.len() >= 16 {
        let most = if op < 172 { 8 } else { 16 };
        if nbytes < 1 || nbytes > most {
            return true;
        }
        return op == 170 && any_needs_more(input, U64, nbytes)
            || op == 172 && any_needs_more(input, U64 << 64 | U64, nbytes);
    }
    false
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let mut refused = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let (op, next) = number(&data, from);
        let (order, next) = number(&data, next);
        let (nbytes, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (input, next) = number(&data, next);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let bytes = &data[start..middle];
        let stops = panics(op, nbytes, bytes);
        let mut same = stops == (status == 1);
        if same && stops {
            refused += 1;
        }
        if same && !stops {
            let answer = match order {
                0 => cases::answer::<BigEndian>(op, nbytes, bytes),
                1 => cases::answer::<LittleEndian>(op, nbytes, bytes),
                2 => cases::answer::<NetworkEndian>(op, nbytes, bytes),
                _ => cases::answer::<NativeEndian>(op, nbytes, bytes),
            };
            same = answer.as_slice() == &data[middle..end];
        }
        if same {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}, of kind {}", from, op);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed ({} of the passed are panics in both)", passed, failed, refused);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
