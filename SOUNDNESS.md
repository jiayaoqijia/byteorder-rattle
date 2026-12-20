# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Reading gives exactly the number that the bytes stand for.** That holds for every slice, both orders, and every type
and number of bytes. The contracts are in [`byteorder/src/lib.rt`](byteorder/src/lib.rt), and the number is defined in
[`byteorder/specs/Lib.antt`](byteorder/specs/Lib.antt).

**Writing leaves exactly the bytes of the number**, and the rest of the slice as it was.

**A call panics only for the reasons that its contract names**: a slice that is too short or of the wrong length, an
`nbytes` that is 0 or too large, or a number that needs more bytes than it was given. A call that returns says that
none of them held.

**Which order has which name.** The contracts of `ByteOrder` are in terms of each type's constant `BIG`.
[`byteorder/proofs/Orders.antt`](byteorder/proofs/Orders.antt) proves that it is `true` for `BigEndian` and `false`
for `LittleEndian`.

**Reading what was written gives the number back**, and writing what was read gives the bytes back. These laws and
more are in [`byteorder/specs/Lemmas.antt`](byteorder/specs/Lemmas.antt).

**Every call on slices ends.** The methods for readers and writers end if the reader's `read_exact` or the writer's
`write_all` does, which this library can't know.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` block. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds
  an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Not by design, but nothing is proved about it |
| Does it behave as the Rust crate does? | 42,900 cases give the same results, and panic in the same cases. The contracts say nothing of the crate |
| What does a reader's method say? | As much as the reader says of its own `read_exact`. For a reader with no contract of its own, that is nothing but the number of bytes that were asked for |
| Is a float's value kept? | The contracts are about its bits, which are kept, also those of a NaN. That `to_f32 (of_f32 x)` is `x` is a lemma of Rattle's library, and not repeated here |
| Is it right on a big-endian machine? | Rattle builds for x86-64 only. `NativeEndian` is `LittleEndian`, and `from_slice_*` relies on that |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the bytes.** It is about 40 lines.
  [`byteorder/proofs/Examples.antt`](byteorder/proofs/Examples.antt) has known values that the proof checker computes
  from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library. Two's complement
  (`signed`, `unsigned`) and the bits of a float (`of_f32`, `to_f32`) are the library's.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.
- The vector test can't catch a panic. It compares the cases where the Rust crate panics with what the contracts
  allow, and doesn't run them.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
