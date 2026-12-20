// Copyright 2026 The byteorder-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `byteorder` 1.5.1.
//!
//! A case is a line `KIND ORDER NBYTES STATUS INPUT OUTPUT`, with all numbers in base 10. INPUT and OUTPUT are numbers
//! of bytes: those of the input follow the line, then those of the output, and then a line break. ORDER is 0 for
//! `BigEndian`, 1 for `LittleEndian`, 2 for `NetworkEndian` and 3 for `NativeEndian`. STATUS is 1 if the crate
//! panicked, and then there is no output. Numbers in the input and the output have their lowest byte first, whatever
//! ORDER is, and a float is its bits. `tests/vector_test/src/cases.rs` has the call for each kind:
//!
//! - 0 to 13: `read_u16`, `read_i16`, `read_u24`, `read_i24`, `read_u32`, `read_i32`, `read_u48`, `read_i48`,
//!   `read_u64`, `read_i64`, `read_u128`, `read_i128`, `read_f32`, `read_f64` of the input. The output is the number in
//!   16 bytes, a signed one with its sign extended.
//! - 20 to 33: `write_*` of the same types. The input is the number in 16 bytes and then the buffer. The output is the
//!   buffer afterwards.
//! - 40 to 43: `read_uint`, `read_int`, `read_uint128`, `read_int128` with NBYTES.
//! - 50 to 53: `write_uint`, `write_int`, `write_uint128`, `write_int128` with NBYTES.
//! - 60 to 69: `read_*_into` for `u16`, `i16`, `u32`, `i32`, `u64`, `i64`, `u128`, `i128`, `f32`, `f64`, into NBYTES
//!   numbers. The output is those numbers.
//! - 80 to 90: `write_*_into` for the same types and then `i8`, into NBYTES bytes that are all 170. The input is the
//!   numbers.
//! - 100 to 109: `from_slice_*` for the ten types.
//! - 120 to 135: `ReadBytesExt::read_u8`, `read_i8` and then the fourteen types, from the input as a reader, again and
//!   again until it fails. The output is each number in 16 bytes, and then in 8 bytes how many bytes the reader has
//!   left.
//! - 140 to 143: the same for `read_uint`, `read_int`, `read_uint128`, `read_int128` with NBYTES.
//! - 150 to 165: `WriteBytesExt::write_u8`, `write_i8` and then the fourteen types, to a `Vec<u8>`, for each number of
//!   16 bytes in the input. The output is the vector.
//! - 170 to 173: the same for `write_uint`, `write_int`, `write_uint128`, `write_int128` with NBYTES.

#[path = "../../vector_test/src/cases.rs"]
mod cases;

use byteorder::{BigEndian, LittleEndian, NativeEndian, NetworkEndian};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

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

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// A number of 16 bytes: often an edge of some width, else random bits of a random width.
    fn value(&mut self) -> [u8; 16] {
        let wide = (self.next() as u128) << 64 | self.next() as u128;
        let bits = self.below(129) as u32;
        let low = if bits == 0 { 0 } else { wide >> (128 - bits) };
        let n = match self.below(8) {
            0 => 0,
            1 => u128::MAX,
            2 => (1u128 << (bits % 128)).wrapping_sub(1),
            3 => 1u128 << (bits % 128),
            4 => !low,
            5 => (-(1i128 << (bits % 127))) as u128,
            _ => low,
        };
        n.to_le_bytes()
    }

    /// A length that is often near `near`.
    fn len(&mut self, near: usize) -> usize {
        match self.below(6) {
            0 => self.below(near + 1),
            1 => near + 1 + self.below(4),
            2 if near > 0 => near - 1,
            _ => near,
        }
    }
}

struct Cases {
    out: Vec<u8>,
    count: usize,
    panics: usize,
}

impl Cases {
    fn case(&mut self, op: usize, order: usize, nbytes: usize, input: &[u8]) {
        let answer = catch_unwind(AssertUnwindSafe(|| match order {
            0 => cases::answer::<BigEndian>(op, nbytes, input),
            1 => cases::answer::<LittleEndian>(op, nbytes, input),
            2 => cases::answer::<NetworkEndian>(op, nbytes, input),
            _ => cases::answer::<NativeEndian>(op, nbytes, input),
        }));
        let (status, output) = match answer {
            Ok(output) => (0, output),
            Err(_) => (1, Vec::new()),
        };
        self.count += 1;
        self.panics += status;
        write!(self.out, "{} {} {} {} {} {}\n", op, order, nbytes, status, input.len(), output.len()).unwrap();
        self.out.extend_from_slice(input);
        self.out.extend_from_slice(&output);
        self.out.push(b'\n');
    }
}

const SIZES: [usize; 14] = [2, 2, 3, 3, 4, 4, 6, 6, 8, 8, 16, 16, 4, 8];
const WIDTHS: [usize; 10] = [2, 2, 4, 4, 8, 8, 16, 16, 4, 8];

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    std::panic::set_hook(Box::new(|_| {}));
    let mut random = Random { state: 20261220 };
    let mut all = Cases { out: Vec::new(), count: 0, panics: 0 };
    for round in 0..400 {
        // The first two orders get most cases, and the two other names a share.
        let order = if round % 8 == 7 { 2 + round / 8 % 2 } else { round % 2 };
        for kind in 0..14 {
            let size = SIZES[kind];
            let buf = random.len(size);
            all.case(kind, order, 0, &random.bytes(buf));

            let mut input = random.value().to_vec();
            if kind == 2 || kind == 6 {
                // These two panic for a number that needs more bytes, so most get one that fits.
                let keep = if random.below(4) == 0 { size + 1 } else { size };
                input[keep..].fill(0);
            }
            let buf = random.len(size);
            input.extend(random.bytes(buf));
            all.case(20 + kind, order, 0, &input);

            let count = random.below(6);
            let mut bytes = random.bytes(count * size);
            if round % 16 == 3 {
                bytes.truncate(random.below(size + 1));
            }
            all.case(122 + kind, order, 0, &bytes);

            let mut numbers = Vec::new();
            for _ in 0..random.below(5) {
                let mut value = random.value();
                if (kind == 2 || kind == 6) && random.below(12) != 0 {
                    value[size..].fill(0);
                }
                numbers.extend(value);
            }
            all.case(152 + kind, order, 0, &numbers);
        }
        for kind in 0..2 {
            let count = random.below(6);
            all.case(120 + kind, order, 0, &random.bytes(count));
            let count = random.below(5);
            let numbers: Vec<u8> = (0..count).flat_map(|_| random.value()).collect();
            all.case(150 + kind, order, 0, &numbers);
        }
        for kind in 0..4 {
            let most = if kind < 2 { 8 } else { 16 };
            let nbytes = match random.below(8) {
                0 => 0,
                1 => most + 1 + random.below(3),
                _ => 1 + random.below(most),
            };
            let buf = random.len(nbytes);
            all.case(40 + kind, order, nbytes, &random.bytes(buf));

            let mut input = random.value().to_vec();
            if random.below(4) != 0 && nbytes < 16 {
                input[nbytes..].fill(0);
            }
            let buf = random.len(nbytes);
            input.extend(random.bytes(buf));
            all.case(50 + kind, order, nbytes, &input);

            let count = random.below(5);
            let mut bytes = random.bytes(count * nbytes);
            if round % 16 == 5 {
                bytes.truncate(random.below(nbytes + 1));
            }
            all.case(140 + kind, order, nbytes, &bytes);

            let mut numbers = Vec::new();
            for _ in 0..random.below(5) {
                let mut value = random.value();
                if random.below(12) != 0 && nbytes < 16 {
                    value[nbytes..].fill(0);
                }
                numbers.extend(value);
            }
            all.case(170 + kind, order, nbytes, &numbers);
        }
        for kind in 0..10 {
            let width = WIDTHS[kind];
            let count = random.below(9);
            let bytes = if random.below(8) == 0 { random.len(count * width) } else { count * width };
            all.case(60 + kind, order, count, &random.bytes(bytes));

            let numbers = random.bytes(count * width);
            let room = if random.below(8) == 0 { random.len(count * width) } else { count * width };
            all.case(80 + kind, order, room, &numbers);
            all.case(100 + kind, order, 0, &numbers);
        }
        let count = random.below(9);
        let numbers = random.bytes(count);
        let room = if random.below(8) == 0 { random.len(numbers.len()) } else { numbers.len() };
        all.case(90, order, room, &numbers);
    }
    // Floats that are not numbers, and the infinities, keep their bits.
    for bits in [0x7fc0_0000u32, 0x7fa0_0001, 0xffc1_2345, 0x7f80_0000, 0xff80_0000, 0x8000_0000] {
        for order in 0..2 {
            let mut input = (bits as u128).to_le_bytes().to_vec();
            input.extend([0; 4]);
            all.case(32, order, 0, &input);
            all.case(12, order, 0, &bits.to_be_bytes());
            all.case(108, order, 0, &bits.to_le_bytes());
            all.case(164, order, 0, &(bits as u128).to_le_bytes());
            all.case(134, order, 0, &bits.to_le_bytes());
        }
    }
    for bits in [0x7ff8_0000_0000_0000u64, 0x7ff4_0000_0000_0001, 0xfff8_1234_5678_9abc, 0x7ff0_0000_0000_0000] {
        for order in 0..2 {
            let mut input = (bits as u128).to_le_bytes().to_vec();
            input.extend([0; 8]);
            all.case(33, order, 0, &input);
            all.case(13, order, 0, &bits.to_be_bytes());
            all.case(109, order, 0, &bits.to_le_bytes());
            all.case(165, order, 0, &(bits as u128).to_le_bytes());
            all.case(135, order, 0, &bits.to_le_bytes());
        }
    }
    std::fs::write(&path, &all.out).expect("cannot write the file");
    println!("oracle: {} cases, {} of them panics, in {}", all.count, all.panics, path);
}
