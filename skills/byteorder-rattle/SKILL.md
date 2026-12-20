---
name: byteorder-rattle
description: "Use byteorder-rattle, proved big-endian and little-endian numbers for Rattle. Use when Rattle code (.rt files) reads numbers from bytes or writes them, such as headers, network packets and file formats, when porting Rust code that uses the `byteorder` crate, or when a proof has to say which number some bytes stand for."
license: GPL-3.0-only
---

# byteorder-rattle

Numbers as bytes, with the highest byte first (big-endian) or the lowest first (little-endian), under the names of
the Rust crate `byteorder`. Its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `byteorder-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/byteorder-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "byteorder_rattle")
   local_path_override(module_name = "byteorder_rattle", path = "../byteorder-rattle")
   ```

3. Add `"@byteorder_rattle//byteorder"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use byteorder::{BigEndian, ByteOrder, LittleEndian, ReadBytesExt, WriteBytesExt};

let mut buf = [0; 4];
LittleEndian::write_u32(&mut buf, 1_000_000);        // buf is [64, 66, 15, 0]
let n = LittleEndian::read_u32(&buf);                // 1_000_000

let mut numbers = [0; 2];
BigEndian::read_u16_into(&[2, 5, 3, 0], &mut numbers);   // [517, 768]

let mut reader: &[u8] = &[2, 5, 3, 0];
let first = reader.read_u16::<BigEndian>();          // Ok(517), and the reader has two bytes left
let mut writer: Vec<u8> = Vec::new();
let done = writer.write_i24::<LittleEndian>(-2);     // Ok(()), and the writer holds [254, 255, 255]
```

- **Methods on slices panic** if the slice is too short. `read_*` and `write_*` use the first bytes and leave the rest.
  The `_into` methods need lengths that fit exactly.
- **`read_uint`, `read_int`, `write_uint`, `write_int`** and their `128` forms take `nbytes` from 1 to 8, or to 16.
  They panic for 0, also `write_uint(buf, 0, 0)`.
- **`write_uint`, `write_u24` and `write_u48` panic** for a number that needs more bytes. **`write_int`, `write_i24`
  and `write_i48` don't**: they write the low bytes, as the Rust crate does.
- **`NetworkEndian` is `BigEndian`, and `NativeEndian` is `LittleEndian`.** `BE` and `LE` are short names.
- **A reader's methods return `io::Result`.** After an error, some bytes may be gone from the reader.
- **There is no `read_u16_into` and the like for readers.** Read into a `Vec<u8>` with `read_exact`, then call
  `BigEndian::read_u16_into`.
- **Generic code** takes `T: ByteOrder` and calls `T::read_u32(buf)`. A new type can implement the trait by giving
  `const BIG: bool`, which the Rust crate doesn't allow.

## Prove with it

`Rattle.byteorder.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `number is_big bytes` | The number that the bytes stand for. `is_big` is `true` for the highest byte first |
| `bytes is_big count n` | The low `count` bytes of `n` in that order |
| `of_big`, `of_little`, `big`, `little` | The same for one order |
| `numbers is_big size count all` | `count` numbers, each from the next `size` bytes |
| `all_bytes is_big size list` | The `size` bytes of each number, one after the other |
| `swapped size n` | The number whose `size` bytes are those of `n` in the opposite order |
| `signed bits n`, `unsigned bits n` | Two's complement, from Rattle's library: to a signed number, and back |
| `streams.Reads gives count value before result after` | What a reader's method did |

What a call leaves in `known`:

| After | The fact is |
|:--|:--|
| `let n = BigEndian::read_u32(buf)` | `known.read_u32.ensures.value : n ≡ number true (take 4 buf.now)`, and `.long_enough : 4 ≤ length buf.now` |
| `let n = LittleEndian::read_i16(buf)` | `n ≡ signed 16 (number false (take 2 buf.now))` |
| `BigEndian::write_u32(buf, n)` | `buf.new ≡ bytes true 4 n ++ drop 4 buf.old` |
| `LittleEndian::write_i16(buf, n)` | `buf.new ≡ bytes false 2 (unsigned 16 n) ++ drop 2 buf.old` |
| `BigEndian::read_uint(buf, k)` | `.value : n ≡ number true (take k buf.now)`, and `.in_range : (1 ≤ k) × (k ≤ 8) × (k ≤ length buf.now)` |
| `BigEndian::read_u16_into(src, dst)` | `dst.new ≡ numbers true 2 (length dst.old) src.now` |
| `BigEndian::from_slice_u32(numbers)` | `numbers.new ≡ map (swapped 4) numbers.old`, and nothing changes for `LittleEndian` |
| `reader.read_u16::<BigEndian>()` | `streams.Reads R-Read.read_exact_gives 2 (number true) reader.old result reader.new` |
| `writer.write_u16::<BigEndian>(n)` | `W-Write.write_all_gives writer.old (bytes true 2 n) result writer.new` |

In generic code the order is `T-ByteOrder.BIG` in a contract, and `generics.T-ByteOrder.BIG` in a proof. A float is
read as `to_f32` or `to_f64` of the number, and written as the bytes of `of_f32` or `of_f64`, from
`Rattle.core.specs.Numbers`.

`Rattle.byteorder.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `number-bytes is_big count n small` | `number is_big (bytes is_big count n) ≡ n`, where `small : n < 256 ^ count` |
| `bytes-number is_big list are` | `bytes is_big (length list) (number is_big list) ≡ list`, where `are : AreBytes list` |
| `signed-number-bytes is_big count n some fits` | The same round trip for a signed `n` that fits in `8 * count` bits |
| `signed-unsigned bits n some fits` | `signed bits (unsigned bits n) ≡ n` |
| `numbers-all_bytes is_big size list small` | `numbers is_big size (length list) (all_bytes is_big size list) ≡ list` |
| `number-below is_big list are` | `number is_big list < 256 ^ length list` |
| `length-bytes is_big count n` | `length (bytes is_big count n) ≡ count` |
| `bits-bytes count` | `2 ^ (8 * count) ≡ 256 ^ count` |

For a fixed size the default tactic often needs no lemma: [`example`](../../example/src/main.rt) proves that a `u32`
comes back from four bytes with `auto` alone. With a variable `nbytes` it doesn't.
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) shows the steps: `take_left` with `length-bytes` gets the
written bytes out of the buffer, and `number-bytes` finishes.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- A function that calls a reader's method has to be `#[partial]`, and its `panics_only_if` has to allow the reader's
  panic: copy both from [`byteorder/src/io.rt`](../../byteorder/src/io.rt).
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
