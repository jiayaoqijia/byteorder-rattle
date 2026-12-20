<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">byteorder-rattle</h1>

<p align="center">
  <strong>Big-endian and little-endian numbers, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/byteorder"><code>byteorder</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20byteorder%201.5.1-42%2C900%20cases-blue" alt="tested against byteorder 1.5.1: 42,900 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/byteorder"><img src="https://img.shields.io/badge/port%20of-byteorder-dea584?logo=rust&amp;logoColor=white" alt="port of: byteorder" /></a>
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

A number of several bytes can be stored with its highest byte first, as network protocols do, or with its lowest byte
first, as most processors do. This library reads and writes numbers in either order: from slices, into slices of
numbers, and from readers and to writers. Here it is proved which number the bytes stand for, which bytes a number
becomes, and when a call panics.

```rust
use byteorder::{BigEndian, ByteOrder, LittleEndian, ReadBytesExt, WriteBytesExt};

let mut buf = [0; 4];
LittleEndian::write_u32(&mut buf, 1_000_000);
assert!(buf == [64, 66, 15, 0]);
assert!(LittleEndian::read_u32(&buf) == 1_000_000);

let mut reader: &[u8] = &[2, 5, 3, 0];
assert!(reader.read_u16::<BigEndian>().ok() == Some(517));

let mut writer: Vec<u8> = Vec::new();
assert!(writer.write_i24::<LittleEndian>(-2).is_ok());
assert!(writer == vec![254, 255, 255]);
```

| Claim | Basis |
|:--|:--|
| Each method reads exactly the number that the definition gives for the bytes, or writes exactly its bytes, panics only for the reasons that its contract names, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate and panics in the same cases, in 42,900 cases | **Tested** |
| Against the Rust crate as rustc builds it by default, 13 of 14 measurements are faster, and reading from a reader is slower. With AVX2 on both sides, most are about equal | **Measured**, on one machine |

**Related work.** A search of GitHub on 20 December 2026 found no other port of this crate's interface to Rattle. Two
things are close:

- [Rattle's own library](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/num/bytes.rt)
  has `from_be_bytes`, `to_le_bytes` and the like for arrays of the exact size, with contracts. This port calls them.
- [vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
  compiles the Rust crate itself, unchanged, in a small program that is proved to be safe for memory.
- [MacHatter1/rattle-bytes](https://github.com/MacHatter1/rattle-bytes/tree/98c07161c89a4215feb3e79b1b2eec03939fade2)
  reads `u8`, `u16` and `u32` in either order with a cursor, under contracts that fix each result. It has an interface
  of its own, and no writer, 64-bit or signed numbers.

Many Rattle projects read and write numbers by hand where they need them. This one adds the crate's interface with
exact contracts: for slices of any length, for 3, 6 and any other number of bytes, for slices of numbers, and for
readers and writers.

## Features

- **Proved from the definition**, for both orders and every number of bytes from 1 to 16.
- **Panics are proved too**: each contract names when a call may panic, and says that a call that returns had none of
  those reasons.
- **Proved laws for callers**: reading what was written gives the number back, also for signed numbers and for slices
  of numbers, and writing what was read gives the bytes back.
- **Readers and writers**: `ReadBytesExt` and `WriteBytesExt` for anything that is `Read` or `Write`, with contracts
  in terms of what the reader or the writer says of itself.
- **No `unsafe`**. The Rust crate copies memory through raw pointers.
- **The names of the Rust crate**, with [a few methods left out](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/byteorder-rattle.git
cd byteorder-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/byteorder.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/byteorder.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about two minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "byteorder_rattle")
local_path_override(module_name = "byteorder_rattle", path = "../byteorder-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@byteorder_rattle//byteorder",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`byteorder/specs/Lib.antt`](byteorder/specs/Lib.antt). A byte is a number below 256, a slice
is a list, and `∷` puts one in front of a list:

```
of_little [] = 0
of_little (byte ∷ rest) = byte + 256 * of_little rest

of_big [] = 0
of_big (byte ∷ rest) = byte * 256 ^ length rest + of_big rest

number is_big bytes = cond is_big (of_big bytes) (of_little bytes)

little zero _ = []
little (suc count) n = n % 256 ∷ little count (n / 256)

big zero _ = []
big (suc count) n = n / 256 ^ count % 256 ∷ big count n

bytes is_big count n = cond is_big (big count n) (little count n)
```

A signed number is read by `signed bits`, which is two's complement in Rattle's library, and written as the bytes of
`unsigned bits`. A float is the number that its bits are.

```mermaid
flowchart LR
    src["<b>byteorder/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>byteorder/specs</b><br/>what bytes stand for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>byteorder/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

`BIG` is `true` for `BigEndian` and `false` for `LittleEndian`, which
[`byteorder/proofs/Orders.antt`](byteorder/proofs/Orders.antt) proves. With `N` for the bytes of a type:

| Method | Promise | Panics only if |
|:--|:--|:--|
| `read_u16` to `read_u128`, `read_u24`, `read_u48` | The result is `number BIG` of the first `N` bytes | The slice has fewer than `N` bytes |
| `read_i16` to `read_i128`, `read_i24`, `read_i48` | It is `signed` of that number | The same |
| `read_f32`, `read_f64` | Its bits are that number | The same |
| `write_u16` to `write_u128` | The first `N` bytes are `bytes BIG N n`, and the rest stays | The same |
| `write_u24`, `write_u48` | The same | The same, or `n` needs more than `N` bytes |
| `write_i16` to `write_i128`, `write_i24`, `write_i48` | The first `N` bytes are the low `N` bytes of `n` in two's complement | The slice has fewer than `N` bytes |
| `read_uint`, `read_uint128` | The result is `number BIG` of the first `nbytes` bytes | `nbytes` is 0, more than 8 or 16, or more than the slice has |
| `read_int`, `read_int128` | It is `signed (8 * nbytes)` of that number | The same |
| `write_uint`, `write_uint128` | The first `nbytes` bytes are `bytes BIG nbytes n` | The same, or `n` needs more than `nbytes` bytes |
| `write_int`, `write_int128` | They are the low `nbytes` bytes of `n` in two's complement | As for `read_uint` |
| `read_u16_into` and the nine like it | Each number is read from the next `N` bytes | The source doesn't have exactly `N` bytes for each number |
| `write_u16_into` and the ten like it | The bytes of each number, one after the other | The same for the destination |
| `from_slice_u16` and the nine like it | For `BigEndian` each number has its bytes in the opposite order, and for `LittleEndian` nothing changes | Never |
| `ReadBytesExt::read_*` | The reader was asked once for `N` bytes. The result is their number, or the reader's error | The reader panics, or as for `read_uint` |
| `WriteBytesExt::write_*` | The writer was given the `N` bytes once, and the result is what it returned | The writer panics, or as for `write_uint` and `write_u24` |

A contract also says that a call that returns had none of its reasons to panic. Every call on slices ends.
[`byteorder/specs/Lemmas.antt`](byteorder/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `number-bytes` | Reading the bytes that were written for a number gives the number, if it fits in that many bytes |
| `bytes-number` | Writing the number that was read gives the same bytes |
| `signed-number-bytes` | The same round trip for a signed number that fits in `8 * count` bits |
| `numbers-all_bytes` | The same for a slice of numbers |
| `number-below` | The number of `count` bytes is below `256 ^ count` |
| `signed-unsigned` | Two's complement, there and back |

[`example`](example) uses the first one for a function that sends a number through `nbytes` bytes.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`byteorder/src/lib.rt`](byteorder/src/lib.rt) and
  [`byteorder/src/io.rt`](byteorder/src/io.rt), and the definition above. The proof checker also computes [known
  values](byteorder/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.
- **The reader and the writer.** A method of `ReadBytesExt` says what the reader's `read_exact` says, and no more. For
  a slice or a `Cursor` that is which bytes it gave. For a reader with no contract of its own it is nothing.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 984 | 534 | 1,202 |

The code is long because the interface is: 107 methods, each with its contract written out beside it. Nearly all of
them are one line that calls one of a few functions, and the default tactic proves those. The proofs by hand are for
the loops over slices of numbers, for the numbers of `nbytes` bytes, for the sign of a number of fewer bytes than its
type has, and for the laws. About 300 lines of them only say that a panic of a reader or a writer is the caller's.

## Design

**One trait, one constant.** The Rust crate writes each method twice, for `BigEndian` and for `LittleEndian`. Here an
order is a type that gives one constant, `BIG`, and every method is written once in the trait and can't be replaced.
Its contract is in terms of `BIG`, so one proof covers both orders, and code that is generic in the order gets the
same contract. The constant is known when the code is compiled.

```mermaid
flowchart LR
    be["<b>BigEndian</b><br/>BIG = true"] --> trait["<b>ByteOrder</b><br/>67 methods, written once"]
    le["<b>LittleEndian</b><br/>BIG = false"] --> trait
    trait --> fixed["<b>Number</b><br/>a type of 2, 4, 8 or 16 bytes"]
    trait --> some["<b>uint</b><br/>1 to 16 bytes"]
    trait --> many["<b>slices</b><br/>one number after the other"]
    fixed --> core["Rattle's from_be_bytes,<br/>to_le_bytes, swap_bytes"]
    many --> fixed
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class fixed,some,many step
    class core done
```

**Whole types.** A number of 2, 4, 8 or 16 bytes goes through Rattle's own conversions between a number and an array,
which are one instruction each.

**Other numbers of bytes.** `read_uint` takes one byte at a time, from the highest down, and for `read_u24` and the
like the number of steps is fixed. Writing copies the low bytes of all eight or sixteen.
A signed number of fewer bytes gets its sign by a shift up and a shift down again.

**Slices of numbers.** The Rust crate copies the memory of the slice in one step, with `unsafe` code. Here a loop reads
or writes one number at a time. The [benchmarks](#benchmarks) show that the compiler makes vector instructions of it.

## API

| Part | Available |
|:--|:--|
| Orders | `BigEndian`, `LittleEndian`, and the names `BE`, `LE`, `NetworkEndian`, `NativeEndian` |
| `ByteOrder`, one number | `read_*` and `write_*` for `u16`, `i16`, `u24`, `i24`, `u32`, `i32`, `u48`, `i48`, `u64`, `i64`, `u128`, `i128`, `f32`, `f64` |
| `ByteOrder`, `nbytes` bytes | `read_uint`, `read_int`, `write_uint`, `write_int`, and the same with `128` |
| `ByteOrder`, slices | `read_*_into`, `write_*_into` and `from_slice_*` for `u16`, `i16`, `u32`, `i32`, `u64`, `i64`, `u128`, `i128`, `f32`, `f64`, and `write_i8_into` |
| `ReadBytesExt`, `WriteBytesExt` | `read_*` and `write_*` for `u8`, `i8` and the fourteen types above, and for `nbytes` bytes |

Both orders have `Clone`, `Copy`, `Debug`, `Default`, `Eq`, `Hash`, `Ord`, `PartialEq` and `PartialOrd`, as in the Rust
crate. They have no values, so `default` panics there and here.

### What is missing

- `ReadBytesExt::read_u16_into` and the eleven like it, which fill a slice of numbers from a reader. The Rust crate
  lets the reader write into the memory of that slice, which safe code can't do. Read the bytes with `read_exact`, and
  then call `ByteOrder::read_u16_into`.
- `read_f32_into_unchecked` and `read_f64_into_unchecked`, which the Rust crate has deprecated.
- A big-endian machine. Rattle builds for x86-64 only, so `NativeEndian` is always `LittleEndian`.
- A `no_std` build, and the feature `i128`, which is always on.

### Where it differs from the Rust crate

- **The trait can be implemented.** The Rust crate seals `ByteOrder`. Here a type implements it by giving `BIG`, and
  can't change any method.
- **`ReadBytesExt` and `WriteBytesExt` are for types of a known size.** Rattle has no `?Sized`. Every such `Read` and
  `Write` has them, as in the crate.
- **After an error, a reader's method has lost the bytes that it read**, as in the Rust crate.

Some details of the Rust crate differ from its documentation, and this port does what the code does. The tests confirm
each of them:

- `write_int`, `write_int128`, `write_i24` and `write_i48` never panic for a number that needs more bytes. They write
  its low bytes. The documentation of `write_int` says that it panics.
- `write_u24` and `write_u48` panic for a number that needs more than 3 or 6 bytes, which their documentation doesn't
  say.
- `write_uint` and `write_uint128` with an `nbytes` of 0 panic for every number, also for 0. They also panic if the
  slice is shorter than `nbytes`, which the documentation doesn't say.
- The documentation of `write_f32_into` and `write_f64_into` has the two lengths the wrong way round, and that of
  `read_i16_into` and others names a `buf` that isn't there.

## Use it with an AI model

[`skills/byteorder-rattle`](skills/byteorder-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/byteorder-rattle
/plugin install byteorder-rattle@byteorder-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/byteorder-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read the header of a PNG chunk, a length and a type of four bytes each, and prove that writing it again gives the
> same eight bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`byteorder/src`](byteorder/src) | The code, with its contracts |
| [`byteorder/specs`](byteorder/specs) | The definition of the bytes, and laws for callers |
| [`byteorder/proofs`](byteorder/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 42,900 cases, and compares each with what the Rust crate 1.5.1 gave: the number, the bytes
and what is left in a slice, or that the crate panicked. Every method is among them, under all four names of the two
orders: slices that are too short and too long, every `nbytes` from 0 to one that is too large, numbers at the edges of
each width, numbers that don't fit, floats that aren't numbers, and readers that end in the middle of a number. One
source file, [`cases.rs`](tests/vector_test/src/cases.rs), makes the calls for both sides. The
[quickstart](#quickstart) has the commands.

The crate panicked in 6,228 of the cases. A panic ends a Rattle program, so the test doesn't run those. It works out
from the contracts whether a case may panic, and that has to be so exactly when the crate did.

<details>
<summary><b>Thirty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `BigEndian` is named for the order with the low byte first
- `read_i16` and `write_u64` use the other order
- `read_u24` reads two bytes, and `write_i48` writes five
- `read_int128` reads one byte fewer
- `write_int` refuses a number that needs more bytes, as `write_uint` does
- `read_u16_into` takes four bytes for each number
- `write_f32_into` writes in the other order
- `from_slice_u32` swaps for `LittleEndian`, and not for `BigEndian`
- a number of a whole type or a float is read in the other order, and a double's bytes aren't swapped
- `read_uint` skips the highest byte, or leaves the lowest out
- `read_uint128` counts a byte as 255 values
- `write_uint` writes the high bytes of the number, and not the low ones
- `write_uint` lets a number of 8 bytes into 7, and `write_uint128` refuses numbers that fit
- the sign of a number of `nbytes` bytes is taken from the wrong bit, or isn't extended all the way
- a slice with bytes left over is accepted for a slice of numbers
- reading a slice of numbers uses the other order, and writing one moves on by one byte for each number
- swapping a slice gives every number the bytes of the first
- a reader's `read_u8`, `read_u32` and `read_uint` have a bit flipped, and its `read_i24` has no sign
- a writer's `write_u8` and `write_u16` have a bit flipped, and its `write_uint128` sends all sixteen bytes

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. A bug was counted
only if the build refused it over a value: an open goal of a contract or of a loop's invariant, or a proof whose
equation no longer fits. Three more were refused only because a step had another name or because of an overflow that
the change itself brought in. They aren't counted, and were planted again in another way.

</details>

## Benchmarks

One number, and the lower the better. `Rust` is `byteorder` 1.5.1, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `read_u64`, big-endian | 0.09 ns | 1.18 ns | **0.08 ns** |
| `read_u32`, little-endian | **0.03 ns** | 0.89 ns | 0.04 ns |
| `read_uint` of 5 bytes, big-endian | **0.52 ns** | 1.33 ns | 0.59 ns |
| `read_i24`, little-endian | 0.59 ns | 1.18 ns | **0.52 ns** |
| `write_u64`, big-endian | **1.05 ns** | 2.08 ns | 1.78 ns |
| `write_uint` of 5 bytes, big-endian | **1.50 ns** | 2.08 ns | 2.08 ns |
| `read_u64_into`, big-endian | **0.16 ns** | 1.33 ns | **0.16 ns** |
| `read_u64_into`, little-endian | **0.16 ns** | 0.19 ns | 0.19 ns |
| `read_u16_into`, big-endian | **0.03 ns** | 0.06 ns | 0.04 ns |
| `read_f64_into`, big-endian | **0.16 ns** | 1.33 ns | **0.16 ns** |
| `write_u64_into`, big-endian | **0.16 ns** | 1.33 ns | 0.20 ns |
| `from_slice_u64`, big-endian | **0.12 ns** | 0.40 ns | **0.12 ns** |
| `read_u32` from a reader, big-endian | 0.67 ns | **0.37 ns** | **0.37 ns** |
| `write_u32` to a writer, big-endian | **2.07 ns** | 2.29 ns | 3.26 ns |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. Each
run handles 8,192 numbers of random bytes 2,000 times, and adds the numbers up or writes them to one buffer. So a figure
well below a nanosecond is a loop that the compiler has turned into vector instructions, and not the time of one call
by itself. That is also why AVX2 changes the Rust figures so much. The reader is a slice and the writer is a `Vec` with
room. Reading from a reader is the one case that is clearly slower here. The port fills a small buffer through
`read_exact` and then reads the number from it, as the crate does, and why that comes out slower wasn't looked into.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for keys and other secrets?

Nothing here looks bytes up in a table, and the only branches on a number are the checks that panic. But nothing is
proved about timing, and the Rust crate makes no promise about it either.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `byteorder` there, or the
methods of Rust's own integers.

### Do I need it at all?

Often not. Rattle's integers have `from_be_bytes` and `to_le_bytes` with contracts, as Rust's do, and for an array of
the exact size they are enough. This library is for code that is generic in the order, for slices, for 3 and 6 bytes or
a number of bytes that is known only when the program runs, and for code that comes from Rust and uses the crate.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //byteorder:byteorder.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/byteorder-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

byteorder-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`byteorder`](https://github.com/BurntSushi/byteorder), copyright (c) 2015 Andrew Gallant, which
is under the Unlicense or the MIT license, as you choose. Its author has no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
