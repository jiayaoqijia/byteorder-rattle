// Copyright 2026 The byteorder-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times reading and writing numbers. This file also compiles against the Rust crate `byteorder`, with which it
// compares: see README.md.

use byteorder::{BigEndian, ByteOrder, LittleEndian, ReadBytesExt, WriteBytesExt};
use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `best` is the time of all rounds together, and `count` how many numbers a round moves, of `size` bytes each.
fn report(name: &str, best: u64, count: usize, size: usize, rounds: usize) {
    let numbers = (count * rounds) as u64;
    let hundredths = best * 100 / numbers;
    let speed = numbers * size as u64 * 100 / best;
    println!(
        "{:<28} {:>4}.{:02} ns a number {:>4}.{:02} GB/s",
        name, hundredths / 100, hundredths % 100, speed / 100, speed % 100
    );
}

const RUNS: usize = 9;
const COUNT: usize = 8192;
const ROUNDS: usize = 2000;

macro_rules! timed {
    ($name:expr, $size:expr, $round:block) => {{
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..ROUNDS $round
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report($name, best, COUNT, $size, ROUNDS);
    }};
}

pub fn all() {
    let data = random(COUNT * 8);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(COUNT * 8, 0);
    let mut wide: Vec<u64> = Vec::new();
    wide.resize(COUNT, 0);
    let mut short: Vec<u16> = Vec::new();
    short.resize(COUNT, 0);
    let mut floats: Vec<f64> = Vec::new();
    floats.resize(COUNT, 0.0);
    LittleEndian::read_u64_into(&data, &mut wide);

    timed!("read_u64, big-endian", 8, {
        let input = black_box(&data);
        let mut sum: u64 = 0;
        for i in 0..COUNT {
            sum ^= BigEndian::read_u64(&input[i * 8..]);
        }
        black_box(sum);
    });
    timed!("read_u32, little-endian", 4, {
        let input = black_box(&data);
        let mut sum: u32 = 0;
        for i in 0..COUNT {
            sum ^= LittleEndian::read_u32(&input[i * 4..]);
        }
        black_box(sum);
    });
    timed!("read_uint of 5, big-endian", 5, {
        let input = black_box(&data);
        let mut sum: u64 = 0;
        for i in 0..COUNT {
            sum ^= BigEndian::read_uint(&input[i * 5..], 5);
        }
        black_box(sum);
    });
    timed!("read_i24, little-endian", 3, {
        let input = black_box(&data);
        let mut sum: i32 = 0;
        for i in 0..COUNT {
            sum ^= LittleEndian::read_i24(&input[i * 3..]);
        }
        black_box(sum);
    });
    timed!("write_u64, big-endian", 8, {
        let numbers = black_box(&wide);
        for i in 0..COUNT {
            BigEndian::write_u64(&mut bytes[i * 8..], numbers[i]);
        }
        black_box(&bytes);
    });
    timed!("write_uint of 5, big-endian", 5, {
        let numbers = black_box(&wide);
        for i in 0..COUNT {
            BigEndian::write_uint(&mut bytes[i * 5..], numbers[i] >> 24, 5);
        }
        black_box(&bytes);
    });
    timed!("read_u64_into, big-endian", 8, {
        BigEndian::read_u64_into(black_box(&data), &mut wide);
        black_box(&wide);
    });
    timed!("read_u64_into, little-endian", 8, {
        LittleEndian::read_u64_into(black_box(&data), &mut wide);
        black_box(&wide);
    });
    timed!("read_u16_into, big-endian", 2, {
        BigEndian::read_u16_into(black_box(&data[..COUNT * 2]), &mut short);
        black_box(&short);
    });
    timed!("read_f64_into, big-endian", 8, {
        BigEndian::read_f64_into(black_box(&data), &mut floats);
        black_box(&floats);
    });
    timed!("write_u64_into, big-endian", 8, {
        BigEndian::write_u64_into(black_box(&wide), &mut bytes);
        black_box(&bytes);
    });
    timed!("from_slice_u64, big-endian", 8, {
        BigEndian::from_slice_u64(&mut wide);
        black_box(&wide);
    });
    timed!("reader, read_u32", 4, {
        let mut reader: &[u8] = black_box(&data[..COUNT * 4]);
        let mut sum: u32 = 0;
        for _ in 0..COUNT {
            match reader.read_u32::<BigEndian>() {
                Ok(n) => sum ^= n,
                Err(_) => break,
            }
        }
        black_box(sum);
    });
    let mut writer: Vec<u8> = Vec::new();
    timed!("writer, write_u32", 4, {
        writer.clear();
        let numbers = black_box(&wide);
        for i in 0..COUNT {
            let _ = writer.write_u32::<BigEndian>(numbers[i] as u32);
        }
        black_box(&writer);
    });
}
