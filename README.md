# blood-samples

[Blood](https://github.com/anomalyco/blood) by example, for people who know TypeScript or Rust. Six small
programs, each written three times: in TypeScript for [Bun](https://bun.sh), in Blood, and in Rust. The
three versions do exactly the same thing, follow the same order, and use matching names, so that you can
read Blood next to the language you know.

Written for Blood 0.0.19, commit
[`2d107f1`](https://github.com/anomalyco/blood/commit/2d107f137191b2c89b36998034017627a48fbf34). Blood is an
early pre-alpha and changes without backward compatibility, so the samples may need changes for later
versions.

The sample programs and their tests were written by an AI model, DeepSeek V4.1 Flash 1214, which learned Blood
from the documentation that comes with it. They were then reviewed by AI and checked with automated tests,
including a comparison of the output of all three versions. In each program, the Blood version was written
first, so the TypeScript and Rust versions may follow its structure more than they would on their own.

| Program | What it does | What it shows |
| --- | --- | --- |
| [`bill`](#bill) | Turns plan, seat, and coupon lines into JSON invoices | Errors as part of a function's type, enums, generated JSON |
| [`undo`](#undo) | A line editor with undo | Ownership: moving, borrowing, and copying |
| [`linkcheck`](#linkcheck) | Finds broken and unsafe links in a site folder | Declared access to the file system, and tests with an in-memory one |
| [`hedge`](#hedge) | Asks two providers and takes the first success | Structured concurrency and cancellation |
| [`ring`](#ring) | A fixed-size queue | Property tests, shrinking, and exhaustive model checking |
| [`tour`](#tour) | Eighteen short sections, one per topic | Most of the language in one file |

Where to start:

- **If you know TypeScript:** `bill`, then `undo` for ownership, which is probably the newest idea.
- **If you know Rust:** `linkcheck` and `hedge`. Ownership will look familiar; declared access to the file
  system and built-in structured concurrency are where Blood differs most.
- **For an overview:** `tour`.

## Layout

```text
programs/undo/
  undo.ts         undo.blood          undo.rs          the program
  undo.test.ts    undo_tests.blood    undo_tests.rs    its tests
  fixtures/                                            inputs and expected output, for all three
```

To read three versions next to each other: `cd programs/undo && nvim -O undo.ts undo.blood undo.rs`.

## Running

You need:

- **Blood** 0.0.19: see [Get started](https://github.com/anomalyco/blood#get-started). It also needs Clang 16 or
  newer. On Linux, install `lld` too: with GNU `ld`, plain `blood test` and `blood run`
  [fail to link](https://github.com/anomalyco/blood/issues/59) in this version.
- **Bun** 1.4 or newer.
- **Rust** 1.100 or newer, only for the Rust versions.
- **strip**, from binutils, only for `scripts/stats.sh`.

The samples were written and tested on Linux x86-64. Clone this repo, and run everything from its top folder:

```sh
bun install                # fast-check, TypeScript, and the types for Bun
blood pkg fetch            # verify, for the Blood tests (about a minute the first time)

blood test                 # don't run Blood commands in parallel
bun test
bun run typecheck          # check the TypeScript types
cargo test

scripts/compare.sh         # type check, build, and compare all three versions with the fixtures
scripts/compare.sh ring    # compare only ring
scripts/stats.sh           # measure the statistics at the end again
```

To build and run one program:

```sh
mkdir -p target/blood target/ts
blood build bill.main -o target/blood/bill
bun build programs/bill/bill.ts --compile --outfile target/ts/bill
cargo build --release -p bill                    # target/rust/release/bill

echo "team 5 SAVE15" | target/blood/bill
```

All build output goes to `.blood/`, `target/`, and `node_modules/`, plus Blood's cache in `~/.cache/blood`.

## The programs

### bill

[TypeScript](programs/bill/bill.ts) · [Blood](programs/bill/bill.blood) · [Rust](programs/bill/bill.rs)

| Compare | TypeScript | Blood | Rust |
| --- | --- | --- | --- |
| Errors | `invoiceOf` throws; its type does not say so | `invoice_of` says `fails { InputError }`, and `?` marks where a failure passes through | `invoice_of` returns a `Result`, also with `?` |
| A missing coupon | `Coupon \| undefined` | `Option<Coupon>` | `Option<Coupon>` |
| JSON | `JSON.stringify` | `@derive(std.Json)`, in the standard library | `serde` and `serde_json`, external crates |

### undo

[TypeScript](programs/undo/undo.ts) · [Blood](programs/undo/undo.blood) · [Rust](programs/undo/undo.rs)

| Compare | TypeScript | Blood | Rust |
| --- | --- | --- | --- |
| `snapshot` | `[...lines]` copies the array and shares the strings | `.clone()` copies the text too | `.clone()` copies the text too |
| `apply` | Gets a reference to the change | Takes the change over with `move`, at the call as well | Takes the change by value; nothing marks the call |

### linkcheck

[TypeScript](programs/linkcheck/linkcheck.ts) · [Blood](programs/linkcheck/linkcheck.blood) · [Rust](programs/linkcheck/linkcheck.rs)

| Compare | TypeScript | Blood | Rust |
| --- | --- | --- | --- |
| `check` | Imports `node:fs`; nothing in its type shows it | Must declare `needs { std.sys.Fs }` | Takes an `Fs` trait written for this program |
| The tests | Real folders | `provide { std.sys.MemFs }`: an in-memory file system from the standard library | A hand-written `MemFs` |

### hedge

[TypeScript](programs/hedge/hedge.ts) · [Blood](programs/hedge/hedge.blood) · [Rust](programs/hedge/hedge.rs)

| Compare | TypeScript | Blood | Rust |
| --- | --- | --- | --- |
| `hedge` | Aborts the loser and waits for it by hand | `race_ok` cancels the loser and waits for it | Cancellation tokens and `tokio::join!`, from external crates |
| Where it runs | One thread | A thread pool; the tests use a deterministic scheduler | Two futures on one thread |

### ring

[TypeScript](programs/ring/ring.ts) · [Blood](programs/ring/ring.blood) · [Rust](programs/ring/ring.rs)

The program is simple; the [tests](programs/ring/ring_tests.blood) are the point. They compare the ring with
a plain list on random input, check every one of the 40 states of a small model, and show that a ring with
a wrap-around bug is caught and that the failure shrinks to a few steps.

| Compare | TypeScript | Blood | Rust |
| --- | --- | --- | --- |
| Random tests | `fast-check` | `verify.property` | `proptest` |
| Every state of the model | `checkConformance`, written by hand | `explore` and `conform`, from Blood's `verify` package | `check_conformance`, written by hand |

The model check covers a capacity of 3 and three different values, not every possible ring.

### tour

[TypeScript](programs/tour/tour.ts) · [Blood](programs/tour/tour.blood) · [Rust](programs/tour/tour.rs) ·
[feature list](programs/tour/FEATURES.md)

One long file with eighteen numbered sections, from values and strings to ownership, effects, concurrency,
and testing. `target/blood/tour` prints them all and `target/blood/tour 6` prints one. Where TypeScript or Rust has no
equivalent, a comment says so.

[FEATURES.md](programs/tour/FEATURES.md) lists which features are shown, partly shown, and not shown. Its
last part, [What Blood refuses](programs/tour/FEATURES.md#what-blood-refuses), has eleven small mistakes with the
compiler's real error messages, and what TypeScript and Rust do with the same code.

## Statistics

Measured with `scripts/stats.sh`, one program at a time, on Linux x86-64. A clean build starts with no caches.
Installed toolchains and downloaded packages are not counted.

- **Blood** 0.0.19, commit [`2d107f1`](https://github.com/anomalyco/blood/commit/2d107f137191b2c89b36998034017627a48fbf34), with Clang 23.1.5
- **Bun** 1.4.5, commit [`a773343`](https://github.com/oven-sh/bun/commit/a7733435c), with **TypeScript** 7.1.2
- **Rust** 1.100.1, commit [`20ddd01`](https://github.com/rust-lang/rust/commit/20ddd0171)

### Lines of code

Without blank lines, comments, and tests.

| Program | TypeScript | Blood | Rust |
| --- | ---: | ---: | ---: |
| `bill` | 103 | 156 | 200 |
| `undo` | 79 | 111 | 129 |
| `linkcheck` | 102 | 133 | 152 |
| `hedge` | 138 | 158 | 161 |
| `ring` | 110 | 144 | 162 |
| `tour` | 1093 | 1004 | 1380 |

This is only a rough guide, because it depends on formatting: `rustfmt` splits code over more lines, for example,
and `tour.blood` has many long ones.

### Size of the binary

Without debugging symbols.

| Program | TypeScript | Blood | Rust |
| --- | ---: | ---: | ---: |
| `bill` | 109 MB | 132 KB | 351 KB |
| `undo` | 109 MB | 122 KB | 346 KB |
| `linkcheck` | 109 MB | 155 KB | 355 KB |
| `hedge` | 109 MB | 389 KB | 480 KB |
| `ring` | 109 MB | 125 KB | 347 KB |
| `tour` | 109 MB | 809 KB | 808 KB |

- **TypeScript:** each binary contains the whole Bun runtime, which is nearly all of the 109 MB. You don't need to
  build at all: `bun programs/undo/undo.ts` runs the source.
- **Rust** keeps debugging symbols by default, and Blood does not, so they were removed from the Rust programs with
  `strip`. As built, those are 30 to 40% larger.

### Disk space for one clean build

Including caches and the binary.

| Program | TypeScript | Blood | Rust |
| --- | ---: | ---: | ---: |
| `bill` | 109 MB | 79.9 MB | 40.5 MB |
| `undo` | 109 MB | 79.5 MB | 496 KB |
| `linkcheck` | 109 MB | 80.5 MB | 508 KB |
| `hedge` | 109 MB | 88.9 MB | 33.1 MB |
| `ring` | 109 MB | 39.0 MB | 496 KB |
| `tour` | 109 MB | 69.9 MB | 62.8 MB |

- **Blood:** most of the space is cache in the project's store. In `bill`, `undo`, `linkcheck`, and
  `hedge`, which use no package, about 45 MB of it is compiled standard library.
- **Rust:** the standard library comes already compiled with the toolchain. `undo`, `linkcheck`, and `ring` need
  no other crates to build, so they leave little more on disk than the program itself. `bill`, `hedge`, and
  `tour` also compile `serde` or `tokio`.

### Disk space for all six together

In one workspace.

| | TypeScript | Blood | Rust |
| --- | ---: | ---: | ---: |
| Built | 655 MB | 72.3 MB | 65.5 MB |
| Built and tested | 655 MB | 165 MB | 429 MB |

- **Blood:** the programs share the cache, so together they take far less than the sum of the separate builds.
- **Rust:** testing adds so much because `cargo test` does not reuse the optimized build. It compiles everything
  again without optimization and with debugging information, plus the crates that only the tests need, such as
  `proptest`. Blood also makes a separate build for tests, but a smaller one, and Bun runs the tests from the source.

### Time for one clean build

| Program | TypeScript | Blood | Rust |
| --- | ---: | ---: | ---: |
| `bill` | 0.8 s | 6.4 s | 6.1 s |
| `undo` | 0.7 s | 5.8 s | 0.4 s |
| `linkcheck` | 0.8 s | 7.0 s | 0.5 s |
| `hedge` | 0.8 s | 13.2 s | 7.0 s |
| `ring` | 0.8 s | 7.6 s | 0.4 s |
| `tour` | 0.7 s | 27.6 s | 10.4 s |

- **TypeScript:** the build is a type check with `tsc --strict`, which takes about 0.5 s, and then `bun build`. Bun
  does not check types itself. It puts the program and its runtime in one file, but does not compile to machine code;
  its engine does that while the program runs. So this is less work than Blood and Rust do.
- **Blood:** clean builds are slow because Blood compiles the parts of its standard library that a program uses, in
  optimized form, with Clang. Clang took 82% of the time for `undo` and 72% for `tour`; checking the Blood code
  itself took 2% and 21%. `blood build --dev` skips the optimization.
- **Rust:** without other crates, there is only the program itself to compile. For `bill`, `hedge`, and `tour`, most of
  the time goes to `serde` or `tokio`.

### Time to build again after changing one line

The line is an error message.

| Program | TypeScript | Blood | Rust |
| --- | ---: | ---: | ---: |
| `bill` | 0.8 s | 0.5 s | 0.4 s |
| `undo` | 1.0 s | 0.6 s | 0.3 s |
| `linkcheck` | 0.9 s | 0.6 s | 0.5 s |
| `hedge` | 0.8 s | 0.8 s | 0.5 s |
| `ring` | 0.9 s | 0.5 s | 0.3 s |
| `tour` | 0.9 s | 2.3 s | 2.2 s |

For TypeScript, both steps start over each time. Blood and Rust keep what they compiled, so only what changed is
compiled again. Changing code that much of a program depends on takes longer: a helper that every section of `tour`
uses took about 5 s in Blood and 2 s in Rust, each measured once.

Each time in the last two tables is the middle one of three runs of `scripts/stats.sh`, and differences of 0.1 or
0.2 s mean nothing. They depend on the machine, and on what each toolchain has compiled in advance, so take them as a
rough comparison, not as a ranking of the languages.

### Size of the toolchains

| Bun | TypeScript | Blood | Rust |
| ---: | ---: | ---: | ---: |
| 110 MB | 35 MB | 240 MB, plus 430 MB for Clang | 650 MB, with `clippy` and `rustfmt` |

Blood needs Clang and its libraries to compile. Rust also needs a linker, usually from GCC, which is not counted here.
TypeScript is only needed for the type check, and `bun install` puts it in `node_modules`.

## License

[MIT](LICENSE). Blood itself is a separate project, not affiliated with this one.
