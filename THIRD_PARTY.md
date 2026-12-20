# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `byteorder`

Copyright (c) 2015 Andrew Gallant, under the [Unlicense](licenses/byteorder/UNLICENSE) or the
[MIT](licenses/byteorder/LICENSE-MIT) license, as you choose. [`licenses/byteorder/COPYING`](licenses/byteorder/COPYING)
is the crate's own note on that.

| Files | Follow |
|:--|:--|
| `byteorder/src/lib.rt` | The interface of version 1.5.1, in its `src/lib.rs`: the trait `ByteOrder` with the names and signatures of its methods, the types `BigEndian` and `LittleEndian`, and their four other names |
| `byteorder/src/io.rt` | The traits `ReadBytesExt` and `WriteBytesExt` of its `src/io.rs`, without the methods that fill a slice of numbers. Each method asks the reader or the writer once, as the crate's does |
| `byteorder/src/uint.rt` | The sign of a number of `nbytes` bytes is extended by two shifts, as in the crate's `extend_sign` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. The
text of the documentation is new, and so is the rest of the code: the crate copies memory with `unsafe` code, and this
port doesn't.

## Byte orders elsewhere in Rattle

Rattle's own library has `from_be_bytes`, `to_le_bytes`, `swap_bytes` and the like with contracts, and this port calls
them. The [README](README.md) names one other project. Nothing here comes from it.

## The examples

`byteorder/proofs/Examples.antt` has values from the documentation of the Rust crate.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
