// Copyright 2026 The byteorder-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What the library gives for a case. tests/oracle compiles this file against the Rust crate `byteorder` to write the
// answers, and the vector test compiles it against this library to compare them. The first lines of tests/oracle say
// what a case is.

use byteorder::{ByteOrder, ReadBytesExt, WriteBytesExt};

// The number that up to 16 bytes stand for, with the lowest first.
pub fn low(bytes: &[u8]) -> u128 {
    let mut value: u128 = 0;
    let mut i = bytes.len();
    while i > 0 {
        i -= 1;
        value = (value << 8) | bytes[i] as u128;
    }
    value
}

// The lowest `size` bytes of a number, with the lowest first.
pub fn put(out: &mut Vec<u8>, value: u128, size: usize) {
    let mut rest = value;
    let mut i = 0;
    while i < size {
        out.push(rest as u8);
        rest >>= 8;
        i += 1;
    }
}

fn copy(bytes: &[u8]) -> Vec<u8> {
    let mut list = Vec::new();
    list.extend_from_slice(bytes);
    list
}

// A buffer after a number was written to it. The number is the first 16 bytes of the input, and the buffer the rest.
macro_rules! written {
    ($input:expr, $n:ident, $buf:ident, $call:expr) => {{
        let $n = low(&$input[..16]);
        let mut $buf = copy(&$input[16..]);
        $call;
        $buf
    }};
}

// Numbers of `$size` bytes each, from the input.
macro_rules! listed {
    ($input:expr, $t:ty, $size:expr) => {{
        let mut list: Vec<$t> = Vec::new();
        let mut i = 0;
        while i + $size <= $input.len() {
            list.push(low(&$input[i..i + $size]) as $t);
            i += $size;
        }
        list
    }};
}

macro_rules! read_into {
    ($f:ident, $t:ty, $zero:expr, $size:expr, $input:expr, $count:expr, $bits:expr) => {{
        let mut dst: Vec<$t> = vec![$zero; $count];
        T::$f($input, &mut dst);
        let mut out = Vec::new();
        for value in dst.iter() {
            put(&mut out, $bits(*value), $size);
        }
        out
    }};
}

macro_rules! write_into {
    ($f:ident, $src:expr, $room:expr) => {{
        let src = $src;
        let mut dst: Vec<u8> = vec![170; $room];
        T::$f(&src, &mut dst);
        dst
    }};
}

macro_rules! from_slice {
    ($f:ident, $src:expr, $size:expr, $bits:expr) => {{
        let mut numbers = $src;
        T::$f(&mut numbers);
        let mut out = Vec::new();
        for value in numbers.iter() {
            put(&mut out, $bits(*value), $size);
        }
        out
    }};
}

// Every number that a reader gives until it fails, and then how many bytes it has left.
macro_rules! read_all {
    ($input:expr, $reader:ident, $call:expr, $bits:expr) => {{
        let mut $reader: &[u8] = $input;
        let mut out = Vec::new();
        loop {
            match $call {
                Ok(value) => put(&mut out, $bits(value), 16),
                Err(_) => break,
            }
        }
        put(&mut out, $reader.len() as u128, 8);
        out
    }};
}

// What a writer holds after each number of the input, of 16 bytes each, was written to it.
macro_rules! write_all {
    ($input:expr, $writer:ident, $n:ident, $call:expr) => {{
        let mut $writer: Vec<u8> = Vec::new();
        let mut i = 0;
        while i + 16 <= $input.len() {
            let $n = low(&$input[i..i + 16]);
            if $call.is_err() {
                $writer.push(255);
            }
            i += 16;
        }
        $writer
    }};
}

fn of_f32(list: Vec<u32>) -> Vec<f32> {
    let mut floats = Vec::new();
    for bits in list.iter() {
        floats.push(f32::from_bits(*bits));
    }
    floats
}

fn of_f64(list: Vec<u64>) -> Vec<f64> {
    let mut floats = Vec::new();
    for bits in list.iter() {
        floats.push(f64::from_bits(*bits));
    }
    floats
}

fn u16_bits(n: u16) -> u128 { n as u128 }
fn u32_bits(n: u32) -> u128 { n as u128 }
fn u64_bits(n: u64) -> u128 { n as u128 }
fn u128_bits(n: u128) -> u128 { n }
fn u8_bits(n: u8) -> u128 { n as u128 }
fn i8_bits(n: i8) -> u128 { n as i128 as u128 }
fn i16_bits(n: i16) -> u128 { n as i128 as u128 }
fn i32_bits(n: i32) -> u128 { n as i128 as u128 }
fn i64_bits(n: i64) -> u128 { n as i128 as u128 }
fn i128_bits(n: i128) -> u128 { n as u128 }
fn f32_bits(n: f32) -> u128 { n.to_bits() as u128 }
fn f64_bits(n: f64) -> u128 { n.to_bits() as u128 }

fn one(value: u128) -> Vec<u8> {
    let mut out = Vec::new();
    put(&mut out, value, 16);
    out
}

pub fn answer<T: ByteOrder>(op: usize, nbytes: usize, input: &[u8]) -> Vec<u8> {
    match op {
        0 => one(u16_bits(T::read_u16(input))),
        1 => one(i16_bits(T::read_i16(input))),
        2 => one(u32_bits(T::read_u24(input))),
        3 => one(i32_bits(T::read_i24(input))),
        4 => one(u32_bits(T::read_u32(input))),
        5 => one(i32_bits(T::read_i32(input))),
        6 => one(u64_bits(T::read_u48(input))),
        7 => one(i64_bits(T::read_i48(input))),
        8 => one(u64_bits(T::read_u64(input))),
        9 => one(i64_bits(T::read_i64(input))),
        10 => one(u128_bits(T::read_u128(input))),
        11 => one(i128_bits(T::read_i128(input))),
        12 => one(f32_bits(T::read_f32(input))),
        13 => one(f64_bits(T::read_f64(input))),

        20 => written!(input, n, buf, T::write_u16(&mut buf, n as u16)),
        21 => written!(input, n, buf, T::write_i16(&mut buf, n as i16)),
        22 => written!(input, n, buf, T::write_u24(&mut buf, n as u32)),
        23 => written!(input, n, buf, T::write_i24(&mut buf, n as i32)),
        24 => written!(input, n, buf, T::write_u32(&mut buf, n as u32)),
        25 => written!(input, n, buf, T::write_i32(&mut buf, n as i32)),
        26 => written!(input, n, buf, T::write_u48(&mut buf, n as u64)),
        27 => written!(input, n, buf, T::write_i48(&mut buf, n as i64)),
        28 => written!(input, n, buf, T::write_u64(&mut buf, n as u64)),
        29 => written!(input, n, buf, T::write_i64(&mut buf, n as i64)),
        30 => written!(input, n, buf, T::write_u128(&mut buf, n)),
        31 => written!(input, n, buf, T::write_i128(&mut buf, n as i128)),
        32 => written!(input, n, buf, T::write_f32(&mut buf, f32::from_bits(n as u32))),
        33 => written!(input, n, buf, T::write_f64(&mut buf, f64::from_bits(n as u64))),

        40 => one(u64_bits(T::read_uint(input, nbytes))),
        41 => one(i64_bits(T::read_int(input, nbytes))),
        42 => one(T::read_uint128(input, nbytes)),
        43 => one(i128_bits(T::read_int128(input, nbytes))),

        50 => written!(input, n, buf, T::write_uint(&mut buf, n as u64, nbytes)),
        51 => written!(input, n, buf, T::write_int(&mut buf, n as i64, nbytes)),
        52 => written!(input, n, buf, T::write_uint128(&mut buf, n, nbytes)),
        53 => written!(input, n, buf, T::write_int128(&mut buf, n as i128, nbytes)),

        60 => read_into!(read_u16_into, u16, 0, 2, input, nbytes, u16_bits),
        61 => read_into!(read_i16_into, i16, 0, 2, input, nbytes, i16_bits),
        62 => read_into!(read_u32_into, u32, 0, 4, input, nbytes, u32_bits),
        63 => read_into!(read_i32_into, i32, 0, 4, input, nbytes, i32_bits),
        64 => read_into!(read_u64_into, u64, 0, 8, input, nbytes, u64_bits),
        65 => read_into!(read_i64_into, i64, 0, 8, input, nbytes, i64_bits),
        66 => read_into!(read_u128_into, u128, 0, 16, input, nbytes, u128_bits),
        67 => read_into!(read_i128_into, i128, 0, 16, input, nbytes, i128_bits),
        68 => read_into!(read_f32_into, f32, 0.0, 4, input, nbytes, f32_bits),
        69 => read_into!(read_f64_into, f64, 0.0, 8, input, nbytes, f64_bits),

        80 => write_into!(write_u16_into, listed!(input, u16, 2), nbytes),
        81 => write_into!(write_i16_into, listed!(input, i16, 2), nbytes),
        82 => write_into!(write_u32_into, listed!(input, u32, 4), nbytes),
        83 => write_into!(write_i32_into, listed!(input, i32, 4), nbytes),
        84 => write_into!(write_u64_into, listed!(input, u64, 8), nbytes),
        85 => write_into!(write_i64_into, listed!(input, i64, 8), nbytes),
        86 => write_into!(write_u128_into, listed!(input, u128, 16), nbytes),
        87 => write_into!(write_i128_into, listed!(input, i128, 16), nbytes),
        88 => write_into!(write_f32_into, of_f32(listed!(input, u32, 4)), nbytes),
        89 => write_into!(write_f64_into, of_f64(listed!(input, u64, 8)), nbytes),
        90 => write_into!(write_i8_into, listed!(input, i8, 1), nbytes),

        100 => from_slice!(from_slice_u16, listed!(input, u16, 2), 2, u16_bits),
        101 => from_slice!(from_slice_i16, listed!(input, i16, 2), 2, i16_bits),
        102 => from_slice!(from_slice_u32, listed!(input, u32, 4), 4, u32_bits),
        103 => from_slice!(from_slice_i32, listed!(input, i32, 4), 4, i32_bits),
        104 => from_slice!(from_slice_u64, listed!(input, u64, 8), 8, u64_bits),
        105 => from_slice!(from_slice_i64, listed!(input, i64, 8), 8, i64_bits),
        106 => from_slice!(from_slice_u128, listed!(input, u128, 16), 16, u128_bits),
        107 => from_slice!(from_slice_i128, listed!(input, i128, 16), 16, i128_bits),
        108 => from_slice!(from_slice_f32, of_f32(listed!(input, u32, 4)), 4, f32_bits),
        109 => from_slice!(from_slice_f64, of_f64(listed!(input, u64, 8)), 8, f64_bits),

        120 => read_all!(input, reader, reader.read_u8(), u8_bits),
        121 => read_all!(input, reader, reader.read_i8(), i8_bits),
        122 => read_all!(input, reader, reader.read_u16::<T>(), u16_bits),
        123 => read_all!(input, reader, reader.read_i16::<T>(), i16_bits),
        124 => read_all!(input, reader, reader.read_u24::<T>(), u32_bits),
        125 => read_all!(input, reader, reader.read_i24::<T>(), i32_bits),
        126 => read_all!(input, reader, reader.read_u32::<T>(), u32_bits),
        127 => read_all!(input, reader, reader.read_i32::<T>(), i32_bits),
        128 => read_all!(input, reader, reader.read_u48::<T>(), u64_bits),
        129 => read_all!(input, reader, reader.read_i48::<T>(), i64_bits),
        130 => read_all!(input, reader, reader.read_u64::<T>(), u64_bits),
        131 => read_all!(input, reader, reader.read_i64::<T>(), i64_bits),
        132 => read_all!(input, reader, reader.read_u128::<T>(), u128_bits),
        133 => read_all!(input, reader, reader.read_i128::<T>(), i128_bits),
        134 => read_all!(input, reader, reader.read_f32::<T>(), f32_bits),
        135 => read_all!(input, reader, reader.read_f64::<T>(), f64_bits),
        140 => read_all!(input, reader, reader.read_uint::<T>(nbytes), u64_bits),
        141 => read_all!(input, reader, reader.read_int::<T>(nbytes), i64_bits),
        142 => read_all!(input, reader, reader.read_uint128::<T>(nbytes), u128_bits),
        143 => read_all!(input, reader, reader.read_int128::<T>(nbytes), i128_bits),

        150 => write_all!(input, writer, n, writer.write_u8(n as u8)),
        151 => write_all!(input, writer, n, writer.write_i8(n as i8)),
        152 => write_all!(input, writer, n, writer.write_u16::<T>(n as u16)),
        153 => write_all!(input, writer, n, writer.write_i16::<T>(n as i16)),
        154 => write_all!(input, writer, n, writer.write_u24::<T>(n as u32)),
        155 => write_all!(input, writer, n, writer.write_i24::<T>(n as i32)),
        156 => write_all!(input, writer, n, writer.write_u32::<T>(n as u32)),
        157 => write_all!(input, writer, n, writer.write_i32::<T>(n as i32)),
        158 => write_all!(input, writer, n, writer.write_u48::<T>(n as u64)),
        159 => write_all!(input, writer, n, writer.write_i48::<T>(n as i64)),
        160 => write_all!(input, writer, n, writer.write_u64::<T>(n as u64)),
        161 => write_all!(input, writer, n, writer.write_i64::<T>(n as i64)),
        162 => write_all!(input, writer, n, writer.write_u128::<T>(n)),
        163 => write_all!(input, writer, n, writer.write_i128::<T>(n as i128)),
        164 => write_all!(input, writer, n, writer.write_f32::<T>(f32::from_bits(n as u32))),
        165 => write_all!(input, writer, n, writer.write_f64::<T>(f64::from_bits(n as u64))),
        170 => write_all!(input, writer, n, writer.write_uint::<T>(n as u64, nbytes)),
        171 => write_all!(input, writer, n, writer.write_int::<T>(n as i64, nbytes)),
        172 => write_all!(input, writer, n, writer.write_uint128::<T>(n, nbytes)),
        _ => write_all!(input, writer, n, writer.write_int128::<T>(n as i128, nbytes)),
    }
}
