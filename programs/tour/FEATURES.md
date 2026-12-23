# tour features

`tour.blood` is one file with eighteen numbered sections. `tour.ts` and `tour.rs` mirror the same
sections, names (in each language's casing) and output. `tour` prints every section; `tour <n>`
prints one (`+7` is accepted too). Every row below comes from the `blood guide` topics read for this
program: `overview`, `std`, `language`, `ownership`, `effects`, `bytes`, `packages`, `concurrency`,
`testing`, `ui`, `perf`, `ffi`, `style`, `naming`, and `traps`.

The matrix is split into **Shown**, **Partly shown**, and **Not shown** tables, each with its own
count. "Shown" means `tour.blood` really uses the feature and its output observes it (or, for
compile-time refusals, the real diagnostic is reproduced below). "Partly shown" names what is used
and what is missing from the same row; "Not shown" gives the reason. For `std`'s large helper
surface a representative choice is enough, so narrower uses are called out in the Partly shown
table rather than hidden inside a Shown row.

The four Blood tests (plain, provided service, property, deterministic concurrency) are inline in
`tour.blood` because 0.0.19 accepts `test` blocks in the entry file, and `verify` is only a
`test_deps` entry; no `tour_tests.blood` is needed.

The TypeScript notes in this file mix tested and untested claims. Results at run time were tested
with Bun 1.4.5, and `tour.ts` passes `tsc --strict` with TypeScript 7.1.2. **Remarks about what
`tsc --strict` would report for other snippets were not tested**; they describe what the type
checker is known to do: it reports a function with a declared non-`undefined` return type when a
`switch` over a union can fall off the end, `strictNullChecks` catches a missing `undefined` check,
and a `never` assignment makes exhaustiveness explicit. It does not track exceptions, ownership,
lifetimes, capabilities/effects, linearity, or integer width/overflow at runtime. Rust notes
describe code compiled with the workspace toolchain.

## Shown (88 rows)

| Guide | Feature | Blood section / where shown | TypeScript | Rust |
| --- | --- | --- | --- | --- |
| language/overview | Package, namespace, qualified names, no imports, `@prelude` names | throughout; `package.blood` | similar — ES modules/imports, built-ins global; tsc checks imports and types | similar — modules/`use`; std prelude |
| language/style | `pub`/`priv` items and fields | throughout | similar — module `export`/file-local, class `private`; tsc checks private access/imports; package boundaries differ | similar — `pub`/private |
| language | `let` is mutable by default (no `let mut`) | throughout | similar — `let` mutable, `const` immutable | different — `let` immutable, `let mut` needed |
| language/overview | Integer types, checked arithmetic, truncating division, no `as` casts (`to_u64`) | 1, 16 | different — IEEE-754 `number`, `Math.trunc`, bitwise masking; tsc annotations do not change runtime width | similar — int types, `as`/`from`; debug checks arithmetic, release wraps |
| language | `str` UTF-8, interpolation, raw strings, mutable `push`, char literals | 1, 10 (`chars`) | similar — template literals, `String.raw`, UTF-16 strings; no char type | similar — `format!`, raw strings, `String`, `char` |
| language | `f64` IEEE-754 double type | 1 | different — one JS `number` type; tsc checks annotations, not runtime width | same — `f64` |
| language | `[T; N]` fixed-size arrays | 1 | different — runtime array; `readonly [number, number, number]` tuple annotation is checked statically by tsc, but tuple types are erased | same — `[T; N]` |
| language | Structs, field defaults, shorthand fields, `..old` update, methods | 2 | similar — objects/classes and spread; defaults need a helper | similar — structs/`..old`/methods; no field defaults |
| language | Enums (unit, named-field, positional), matching, tuples | 2 | different — discriminated unions and switches; tuples are arrays | same — enums, `match`, tuples |
| language | Recursive enum with `Box<Expr>` | 2 | different — recursive union needs no Box; GC references | same — recursive enum behind `Box` |
| language/ownership | `@derive(Copy)` vs affine move/`.clone()` vs `linear` | 2, 6, 12 | different — GC/references, spread copies; no linear types | similar — `Copy`/`Clone` moves; no `linear` keyword |
| language | Refined type `type Percent = u64 where self <= 100`, `Percent.check`, constructor | 9 | different — types erased at runtime; runtime check/constructor needed; tsc checks static annotations, not the range rule | similar — checked newtype |
| language | Pattern matching: `is`, guards, `let ... else`, match alternatives, rest `..` | 2, 3 | similar — runtime branches/destructuring; tsc --strict catches a missing `undefined` check and some falling-off switch paths, and `never` gives explicit exhaustiveness; no exception/effect tracking | same — exhaustive `match`, `if let`, `let-else`, `..` |
| language | `let` struct destructuring patterns (`let Point { x, y } = p`) | 2 | similar — object destructuring | same — pattern destructuring |
| language | `is .A \| .B` alternative patterns in an `if` condition | 3 | similar — runtime union test; tsc narrows unions | similar — `matches!` with `\|` patterns |
| language | `if` as an expression (both branches yield a value) | 3 | similar — ternary expression | same — `if` expression |
| language | Loops: `for` ranges/iteration, stateful `loop`/`continue`/`break`, comprehension | 5 | similar — `for`, `while`, array `map`/`filter` | similar — `for`, iterators, `loop`; no comprehension |
| language | `for ... else` | 5 | different — no loop-else; flag/break helper | different — no loop-else; explicit flag |
| language | `for x in mut xs` and `for x in move xs` | 5 | different — JS `for..of` values are snapshots; copied arrays model in-place update/consumption | similar — `&mut` iteration and `into_iter()` |
| language | Closures: inline/trailing, zero-arg `{ => ... }`, typed callback `A -> B from { f }`, second-class | 7 | different — first-class arrow functions, no ownership/escape clauses | different — first-class closures and `Fn` traits |
| language | Generics: generic functions/structs, trait bounds, `trait`/`impl`, `Self` | 8 | similar — generic functions/classes/interfaces; structural and erased; tsc checks compatibility | same — generics, traits, `Self` |
| language | `T: ?Discard` generic linear passthrough | 8 | different — no linear bounds/tracking | different — ownership moves exist; no linear trait bound |
| language/effects | Typed failures: `fails { E }`, `fail` variants, `?`, `??`, `try`/`catch`, pure pattern guards | 4, 5, 6 | different — exceptions plus `??`/try-catch; tsc --strict does not track thrown errors or effects | similar — `Result`, `?`, `unwrap_or`, `match`; no `fails` row |
| language/effects | `Result<T, E>` values with `.Ok`/`.Err` | 3, 4 | similar — discriminated-union model; tsc checks tag narrowing | same — `Result` enum |
| language | `?` on `Option<T>` and `Result<T, E>` | 4, 10 | similar — early return on absent/error value (no `?` operator) | same — `?` on both |
| language/effects | `\|` between catch patterns | 4 | similar — one catch block checking two discriminated cases | similar — `\|` in a `match` arm |
| language/effects | `_ => ?` fallthrough rethrows unhandled failure | 4 | different — no typed catch arms; rethrow explicitly | similar — `Err(other) => Err(other)` |
| language/effects | `needs { S }`, `provide { L }`, service `default` layer, `layer`, forwarding wrapper `..`, `bundle` | 11 | different — explicit objects/closures; no service graph or layer manifest | different — traits/generic parameters passed explicitly |
| language/effects | Stateful layer constructor args, `let` state, `defer` teardown, LIFO lifecycle | 11 | different — explicit setup/dispose closures; caller must order teardown | different — RAII struct constructor/`Drop`, LIFO construction order |
| language/effects | Wrapping layer stacked twice with arguments | 11 | different — nested wrapper objects with manual dispose | different — nested wrapper structs |
| language/effects | Layer with `fails { E }` whose initialization fails and is caught | 11 | different — fallible factory throws; caller catches | different — fallible constructor returns `Result` |
| effects | `defer`/`errdefer`: LIFO on success/failure; `defer` runs on early `return`; `errdefer` only on failure | 12 | similar — `try`/`finally` and explicit cleanup stack; no `errdefer` keyword | similar — `Drop` guard and explicit error-branch cleanup; no `errdefer` keyword |
| ownership | Owners/views, `view str`, `Vec<view str>`, `.to_owned()`, `.clone()`, explicit clone ladder | 6, 13 | different — immutable strings, GC references, no borrow lifetimes | similar — borrows, `&str`, slices, `to_owned`, `clone` |
| ownership | Read params borrow; `mut`/`move` on parameters and at call sites | 6, 12 | different — primitives copy, objects alias; no borrow checker | same — `&`/`&mut` and moves at call sites |
| ownership | Struct with a `view T` field | 6 | different — no view fields/lifetimes; string field copies/retains the value | similar — `&'a T` field with an explicit lifetime |
| ownership | `std.mem.take`/`std.mem.replace` and `std.mem.swap` | 6 | different — reassign `undefined`/value and destructuring swap | similar — `mem::take`/`mem::replace`/`mem::swap`, `Option::replace` |
| ownership | Slice `.to_vec()` copies a view into an owning `Vec` | 6 | different — `.slice(1)` copies into a new array | same — `to_vec()` |
| ownership | Linear value inside `Vec` (`new_linear`/`push_linear`/`drain_with`) and `Option<T>` | 12 | different — GC references, no linear-item discipline | different — normal `Vec`/`Option` moves, no linear tracking |
| ownership | `Shared`/`Channel` atomic reference counting and linear `Shared.release*` | 15 | different — GC; no linear handle | similar — `Arc` (not linear) |
| ownership | Arena-provided slices confined to `provide { std.mem.Arena }` | 12; escape refusal below | different — ordinary arrays/GC | different — no lexically scoped arena slice in std |
| ownership/naming | Ownership-prefixed conversions `as_*`, `to_*`, `into_*`, `from_*` | 6, 9, 10, 13, 15 | similar — naming convention only | similar — naming convention only |
| bytes | `[u8]`, `[u8; N]`, `Vec<u8>`, `Bytes`, slicing, and byte-string literals | 13 | similar — `Uint8Array`, `DataView`, `TextEncoder` | same — arrays, slices, `Vec<u8>` |
| bytes | `Bytes` growable buffer `push_str`/`push_byte`/`push_u32_be`/`put_u32_be`/`view_of`/`to_str`; framing | 13 | similar — typed arrays/`DataView` | similar — `Vec<u8>` and slices |
| bytes | UTF-8 `validate_utf8`/`is_valid_utf8`/`to_str` failure/`from_utf8_lossy` | 13 | similar — fatal/lossy `TextDecoder` | similar — `str::from_utf8`, `from_utf8_lossy` |
| bytes | `Reader`/`Writer` binary encode and decode | 13 | similar — `DataView` over buffers | similar — manual byte/slice decoding |
| bytes | `@derive(bind.Pack)`, `bind.reader`/`unpack`/`finished`, `varint_len`, `zigzag` | 13 | different — manual `Uint8Array` and varint | different — manual bytes and varint (no crate added) |
| packages | `package.blood` (`name`, `entry`, `test_deps`) | `package.blood` | similar — `package.json` | similar — `Cargo.toml` |
| packages | `workspace.blood` members | workspace root | similar — workspace config | similar — Cargo workspace |
| packages | Package `.Blood` dependency and `package.lock` | `package.blood` (`verify`), root `package.lock` | similar — local package/lockfile | similar — `Cargo.toml`/`Cargo.lock` |
| concurrency | `Tasks` service, `PoolTasks` root, `Tasks.Deterministic` test layer | 14, 15, 18 | different — event loop/`Promise`; no service layers | similar — tokio runtime; `#[tokio::test]` |
| concurrency | `scope`, `scope(max_concurrency = N)`, `fork`, `Task.join_ok` | 14 | different — no lexical task scope or worker cap; promises/`Promise.all` plus a local worker pool approximate | different — no lexical scope/cap; `tokio::spawn`/`join!` (cap not enforced in this translation) |
| concurrency | `Task.join` returning a failure, `Task.cancel` | 14 | different — rejected promises; `AbortController` plus a cancellable timer model cancellation | different — `JoinHandle`/`Result`; `JoinHandle::abort` drops the future |
| concurrency | `all`, `race`, `race_ok`; `all` cancels siblings on failure | 14, 18 | different — `Promise.all`/`race`/`any`; explicit abort and wait for siblings | different — `tokio::join!` and `select!`; the losing future is dropped/cancelled at its next await; `race_ok` keeps a failed sibling pending instead of cancelling |
| concurrency | `with_timeout` that really times out (10 ms deadline vs 1 s sleep) and fast path | 14 | similar — timer plus `AbortController` and cancellable sleep | similar — `tokio::time::timeout` with the `time` feature |
| concurrency | `scope_token`/`CancelToken.cancel`/`is_cancelled`; `CancelSource` new/token/cancel/close | 14 | similar — `AbortController`/`AbortSignal` | similar — `CancellationToken` (not linear) |
| concurrency | `par_map` | 15 | different — `Promise.all` over map on one JS thread | similar — scoped `std::thread` workers |
| concurrency | `Atomic` new/fetch_add/load/orderings | 15 | similar — `SharedArrayBuffer`/`Atomics` | same — `AtomicU64`/`Ordering` |
| concurrency | `Atomic.compare_exchange` | 15 | similar — `Atomics.compareExchange` | same — `AtomicU64::compare_exchange` |
| concurrency | `Mutex` new/with/into_inner | 15 | different — no built-in Mutex; single-threaded event loop model | same — `std::sync::Mutex` |
| concurrency | `Shared` new/with/release; `Shared.share` + `with_mutex` across forks | 15 | different — GC references/shared object; no linear shared handle | similar — `Arc` + `Mutex` across scoped threads |
| concurrency | `Channel` producer/consumer via `Sink` (`new`/`sink`/`try_send`/`recv`/`into_vec`/`Sink.release`) and `Channel.close` | 15 | different — local FIFO class with sink/close semantics | similar — `mpsc` + cloned sink handle + `AtomicBool` close |
| concurrency | `WaitFlag` new/notify_all/wait_timeout/close | 15 | similar — `Atomics` flag on a shared buffer | similar — `AtomicBool` |
| testing | `test` blocks inline in the entry file, `test_deps`, all four Blood test kinds | 18; all four tests inline in `tour.blood` | similar — `bun:test`; tests separate or inline | similar — `#[test]`/`#[tokio::test]` module |
| testing | `assert` (the test runner provides `RecordAsserts`) and `std.test.assert_eq` | 18 | similar — `expect`/assertions | same — `assert!`/`assert_eq!` |
| testing | Seeded test `(seed: u64)`, `verify.property`, `std.Tape`, `uint_span` | 18 | similar — `fast-check` seed/options | similar — `proptest` fixed seed |
| testing | Provided services `std.sys.MemFs`, `std.sys.Clock.Fixed` | 18 | similar — in-memory `MemFs` test double; fixed clock value is in section 11 (no Clock service) | similar — `MemFs` trait double and `FixedClock` test |
| perf | `pub fn bench_*(mut b: std.perf.Bencher) -> u64` with `b.step()` and `wrapping_add` | 17 (`bench_sum` defined for `blood bench`) | different — no benchmark convention | different — no built-in bench hook; Criterion is external |
| perf | `@overflow(wrap)` and default checked arithmetic; `wrapping_add` | 16 (`wrap_add`), 17 (`bench_sum`) | different — explicit bitmask; no checked integer type | similar — `wrapping_add`; debug checks, release wraps |
| perf | `@derive(std.SoA)` columnar storage | 17 | different — plain parallel arrays | different — hand-written columns |
| perf | Layout `std.mem.size_of`/`align_of` and `@align(16)` | 17 | different — no struct layout; typed-array measurements with the non-measured values marked written in to match | similar — `size_of`/`align_of`, `#[repr(align(16))]` |
| ffi | `@repr(C)` and `bind.Pack` | 17, 13 | different — no struct layout/derive | similar — `#[repr(C)]`; Pack manual |
| style | Model states with enums, avoid impossible bool combinations | 2, 4, 9 | similar — discriminated unions | same — enums |
| style | Explicit `.clone()`/views; borrow with `get_view`; avoid hidden clones | 5, 6, 7, 11 | different — JS copies by reference/GC | similar — `&`/`clone` |
| style/naming | snake_case files/functions/fields, UpperCamel types/variants, kebab app names, one vocabulary | throughout; 5, 6, 9 | similar — camelCase functions instead | same — snake/PascalCase |
| traps | No guaranteed tail calls; stateful `loop` | 5 | similar — loops only | similar — loops only |
| std | `str` core used here: `len`, slicing, `split_views`, `chars` | 1, 6, 10 | similar — JS string methods | similar — `str` methods |
| std | `std.text.show`, `join`, `push_u64`, `from_utf8_lossy` | 1, 9, 11, 13 | similar — template/array join and `TextDecoder` | similar — `format!`, `join`, `String::from_utf8_lossy` |
| std | `Vec` core used here: `new`, literal, push, sort, get, comprehension/map/filter/fold, any/all, find_index, sort_by | 5, 7 | similar — array methods | similar — `Vec` and iterator methods |
| std | `Map`/`Set` core used here: `new`, insert, `get_view`, `keys_view`, `contains`, `len` | 5 | similar — `Map`/`Set` preserve insertion order | different — `BTreeMap`/`BTreeSet` sorted; no std `OrderedMap` |
| std | `std.path` `join`, `parent`, `normalize` | 10 | similar — `node:path` | similar — `std::path` (`normalize` manual) |
| std | `std.time` `parse_rfc3339`, `add`, `format_rfc3339`, `seconds`/`millis` durations | 10, 14 | similar — `Date` | different — no RFC 3339/timezone in std; manual helper |
| std | `std.bigint.BigInt` `parse`, `add`, `from_u64`, `to_str` | 10 | same — native `BigInt` | different — no bigint crate; `u128` covers the example |
| std | `std.json` `encode`/`decode`/`Cursor`/`field`/`as_u64`/`as_str`/`index` | 9, 10 | similar — `JSON.stringify`/`parse`; no cursor | similar — serde/serde_json, `Value` tree |
| std | `std.sys.Fs`/`MemFs` `write`, `read_text`, missing-read failure | 18 | similar — memory-map test double | similar — `MemFs` trait double |
| std | `std.sys.Stdio` `write_out`/`eprintln`; `Env.arg` | `main` | similar — stdout/stderr/process argv | similar — stdout/stderr/`std::env::args` |
| std | `std.slice.new` under `provide { std.mem.Arena }` | 12 | different — ordinary arrays | different — ordinary stack array |
| overview | `main` returns `u8` exit status; CLI argument selection; `+7` accepted; usage error exits 2 | `main`; fixtures `section7`/`plus7`/`bad_section` | similar — `run` returns status, CLI sets `process.exitCode`; `+7` accepted | same — `ExitCode`; `+7` parses |
| language/ownership | Compile-time refusals demonstrated: the 11 diagnostics in "What Blood refuses" | What Blood refuses | Bun runtime results for each snippet; tsc --strict catches some static cases (a falling-off switch with declared return type, a missing `undefined` check via strictNullChecks, explicit exhaustiveness with `never`) but has no ownership/linear/effect checks | similar compile checks on moves/match/borrows; no effects/linear/refinement |

## Partly shown (23 rows)

| Guide | Feature | What is shown | Missing / why | TypeScript | Rust |
| --- | --- | --- | --- | --- | --- |
| language | `while` header, including `while expr is Pattern` | ordinary `while b.step()` in `bench_sum` (17) | `while expr is Pattern` not shown — ordinary `while`/`is` is enough | similar — ordinary `while` | similar — `while`; `while let` is separate |
| packages | Package source kinds `.Blood`/`.Path`/`.Git` | `.Blood` `verify` test dependency in `package.blood` | `.Path`/`.Git` not shown — would need extra package fixtures and a lock entry | similar — local package/lockfile | similar — path/git dependencies |
| concurrency | `Atomic` operations beyond add/load/compare_exchange | new, fetch_add, load, compare_exchange/orderings (15) | `swap`/`fetch_and`/`fetch_or` not shown — representative atomic ops suffice | similar — `Atomics` | same — `Atomic*` methods |
| testing | `verify.property` shrinking/replay/regress, `verify.check`, `verify.compare` | passing seeded 100-trial property (18) | failing/shrinking/replay/`check`/`compare` not shown — a passing tour cannot include a failing property (`ring` demonstrates shrinking) | similar — `fast-check` shrinking | similar — `proptest` shrinking |
| perf | `@budget(max_steps:, max_heap_allocs:, max_buffer_copies:)` and budget traps | `budgeted` constrained with zero heap/buffer copies (16) | exceeding a budget and trapping/refusing is not shown — it would stop the tour; budget refusal can be checked on a scratch copy | different — no compile-time budget attribute | different — no budget attribute |
| perf | `@inline`, `@inline(always)`, `@inline(never)`, `@cold` | `@inline` and `@cold` (17) | `always`/`never` argument variants not shown — argument forms of the same hint | different — no inline/cold attributes | similar — `#[inline(always)]`/`#[inline(never)]`/`#[cold]` |
| perf | SIMD `std.simd` (`u8x16` splat/reduce_add; load/store/`u8x32`/bitmask) | `u8x16.splat` and `reduce_add` (17) | other SIMD ops not shown — one vector sum represents the surface | different — no portable SIMD; byte loop | different — stable `std::simd` unavailable; loop |
| perf | `@derive(Eq, Ord)` tag-first, `CachePadded<T>`, `@align(128)` | `@align(16)` and derived `Ord` comparison (17, 9) | tag-first derives, `CachePadded<T>`, `@align(128)` not shown — padding/tag order is not observable in portable output | different — no layout control | similar — `#[repr(align(16))]`; `CachePadded` is external |
| perf | Clone avoidance: `get_view`, reuse buffers, `append_move`, no `remove(0)`, `SecureMap` | `get_view` (5) and view slices (6) | buffer reuse, `append_move`, `remove(0)` avoidance, `SecureMap` not shown — core borrow/view rules shown; reuse is not observable in this output | different — JS references/GC; no manual buffer reuse control | similar — `get`/`copied`/`clear`/`retain` |
| style | Builders/trailing closures; fluent `with_*` on `Copy` receivers; struct update | trailing closures (7) and struct `..old` update (2) | fluent `with_*` methods not shown — not needed | similar — methods/chaining | similar — builder methods |
| naming | Lifecycle/removal names `get`, `take`, `pop`, `close`, `into_*`, `remove`, `swap_remove` | `get`, `take`, `replace`, `sort`, `into_vec`, `close`, `swap` (2, 5, 6, 9, 13, 15) | `remove`/`swap_remove`/`pop` not shown — no removal demo needed | similar — conventions | similar — conventions |
| std | `str` helpers `byte`, `starts_with`, `ends_with`, `contains`, `find`, `trim`, `split`, `lines`, `replace`, `floor_char_boundary` | `len`, slicing, `chars`, `split_views` (1, 6, 10) | other helpers not shown — representative text operations | similar — JS string methods | similar — `str` methods |
| std | `std.text` `push_i64`, `from_utf8`, `from_utf8_slice` | `show`, `join`, `push_u64`, `from_utf8_lossy` (1, 9, 11, 13) | `push_i64`/`from_utf8`/`from_utf8_slice` not shown — representative | similar — template/array join/`TextDecoder` | similar — `format!`, `join`, `String::from_utf8` |
| std | `Vec` methods `pop`, `remove`, `swap_remove`, `retain`, `dedup`, `insert`, `truncate`, `sort_by_key`, `with_capacity`, `append_*` | `new`, literal, push, sort, get, map/filter/fold, any/all, find_index, sort_by (5, 7) | remaining methods not shown — representative subset | similar — array methods/splice | similar — `Vec` methods |
| std | `Map`/`Set` `OrderedMap`, `for_each`, removal-order variants (`shift_remove` etc.) | `new`, insert, `get_view`, `keys_view`, `contains`, `len` (5) | `OrderedMap`/`for_each`/`shift_remove` not shown — representative | similar — `Map`/`Set` preserve insertion order | different — `BTreeMap`/`BTreeSet`; no std `OrderedMap` |
| std | `std.num` `parse_i64`, `parse_f64`, `min`/`max`/`clamp` | `parse_u64` (4) | other helpers not shown — representative | similar — `Number`/`BigInt` parsing | similar — `parse`, `Ord`, `clamp` |
| std | `Option`/`Result` helper methods (`map`, `and_then`, `unwrap_or`, `ok`/`err`) | construction, `??`, `match`, `?`, `is_none` (3, 4, 5, 6, 9, 10) | helper methods not shown — representative; explicit matching/`??` used instead | different — `T \| undefined` and discriminated unions | same — `Option`/`Result` methods |
| std | `std.path` `relative`, `OsPath` | `join`, `parent`, `normalize` (10) | `relative`/`OsPath` not shown — representative | similar — `node:path` | similar — `std::path` |
| std | `std.time` dates/durations/weekdays/zone helpers beyond the fixed example | `parse_rfc3339`, `add`, `format_rfc3339`, `seconds`/`millis` (10, 14) | other date helpers not shown — fixed timestamp suffices | similar — `Date`/`Intl` | different — no RFC 3339/timezone in std; no time crate added |
| std | `std.bigint.BigInt` arithmetic beyond parse/add/from_u64/to_str | parse, add, `from_u64`, `to_str` (10) | other arithmetic not shown — one huge value | same — native `BigInt` | different — no bigint crate; `u128` covers the example |
| std | `std.json` pretty printing, `Value`/`Doc` | `encode`/`decode`/`Cursor` and cursor accessors (9, 10) | pretty/DOM/`Doc` not shown — compact JSON and streaming cursor suffice | similar — `JSON.stringify`/`parse` | similar — serde/serde_json and `Value` |
| std | `std.sys.Fs` `exists`/`open`/`list`/`close` etc. | `write`/`read_text` roundtrip and missing-read failure via `MemFs` (18) | other Fs ops not shown — in-memory roundtrip suffices | similar — Node fs plus in-memory fake | similar — `std::fs` plus trait fake |
| std | `Stdio.read_in` and `Env.var` | `Stdio.write_out`/`eprintln` and `Env.arg` (`main`) | `read_in`/`Env.var` not shown — tour takes args, not stdin/env | similar — process stdio/argv/env | similar — `println!`/env args |

## Not shown (37 rows)

| Guide | Feature | Why not shown | TypeScript | Rust |
| --- | --- | --- | --- | --- |
| effects | Infallible cleanup helpers, `jump_out_of_defer`, failing `defer` rules | cleanup in the demo does not fail; failing `defer`/`jump_out_of_defer` are refusal cases, not needed for the tour | similar — `finally` cannot silently return | different — `Drop` cannot return errors |
| effects | `blood --json check` and diagnostic-code report | CLI output, not program output; the refusals below quote real messages | different — no Blood project checker | similar — rustc JSON diagnostics |
| ownership | 24-byte buffers, 23-byte inline `str`, static/borrowed storage | layout detail is not observable in portable output | different — GC strings/arrays | similar — compact `String`/`Vec`, no guarantee |
| ownership | `Vec.replace` / `Vec.take` | `std.mem.take`/`replace` and `std.mem.swap` cover swaps; the Vec-specific helpers are not needed | different — reassign/`undefined` | similar — `Vec::swap`/`Option::replace` |
| ownership | `Vec.pop_linear` / `Vec.view_linear` | `new_linear`/`push_linear`/`drain_with` show linear containers; other linear Vec APIs are representative choices | different — no linear types | different — no linear tracking |
| bytes | `Bytes.slice_mut`/`resize`/`zeroed`/`consume`; `Writer.push_hex` etc. | core buffer, framing, UTF-8, and binary encode/decode shown | similar — typed arrays | similar — `Vec` methods |
| bytes | Byte scan helpers (`find_byte`, `next_line`, `common_prefix_len`, raw line iteration) | core bytes/UTF-8/encoding shown | similar — `indexOf`/`TextEncoder` | similar — slice operations |
| bytes | Raw I/O `std.os.filter`, `Stdio.read_in`/`read_all_bytes`, `Fs.read_into` | tour takes arguments and writes stdout; no stdin or filter needed | similar — Bun/Node stdio | similar — `std::io` |
| packages | Capability `caps`, `grants`, host ceilings | tour uses std host services and the `verify` test dependency only; no restricted manifest | different — no capability system | different — no capability system |
| packages | `blood pkg add/remove/update/lock/fetch/why/info`, publishing | store/network CLI; no downloads | similar — package-manager CLI | similar — `cargo` CLI |
| packages | `std-store`, `$BLOOD_STD_STORE` | toolchain/runtime configuration, not program output | different — no equivalent | similar — sysroot/cache |
| concurrency | `SimClock` | real `PoolTasks`/tokio/JS timers with a 10 ms deadline versus a 1 s sleep keep output deterministic; virtual time not needed | different — no virtual clock layer | similar — no `SimClock` layer |
| concurrency | `par_for`, `par_map_dynamic`, `par_for_chunks_mut`, work stealing | `par_map` demonstrates the `Tasks` surface | different — worker threads not built in | similar — threads; Rayon not in workspace |
| concurrency | `Shared` atomic variants (`new_atomic`/`with_atomic`/`release_atomic`) | `Shared.new`/`with`/`release` and `new_mutex`/`share`/`with_mutex` shown | different — GC references | similar — `Arc`; not linear |
| concurrency | `Channel` blocking `send`, `try_recv`, `close_drain`, linear draining variants | sink/try_send/recv/into_vec/close shown | different — array queue nearest | similar — `mpsc`; not MPMC/linear |
| concurrency | Worker capture rules (`Shareable`, `worker_violation`) | no unsafe worker captures in the examples | different — no ownership capture checker | similar — `Send`/`Sync` checks |
| testing | `TempDir`, `Clock.Test`/`TestControl`, `Env.Test`, `Stdio.Capture`, `Random.Fixed`, `Fs.Empty` | `MemFs`/`Clock.Fixed` keep tests deterministic and filesystem-free | similar — temp dirs/mocks | similar — temp dirs/traits |
| testing | `verify.Model`/`spec`/`explore`/`liveness`/`conform`/`linearizable`/`simulate`/`campaign`/mutation/`Proof`/replay tokens | specialized verification APIs; `ring` covers model conformance | different — none built in | different — none built in |
| testing | `dbg(expr)` and source-coordinate stderr output | stderr with source coordinates would pollute deterministic output | similar — `console.log`/Bun inspector | similar — `dbg!` |
| testing | `blood test` flags (`--seeds`, `--fuzz`, `--replay`, `--engine`, `--trace`, `--show-output`, `--slowest`, `--update`, `--list`) | CLI runner flags, not program output | similar — `bun test` flags | similar — `cargo test` flags |
| testing | Test process contract: zero matches exits 2; seeds/fuzz/replay tokens | all tests match; normal run shown | similar — test runner | similar — test runner |
| ui | `pkg/ui`: `ui.app.run`, `Runner`, scenes/windows, `ui.kit`, fields/editors, styles, motion, `Cmds`, headless `FakeShell` | needs the `pkg/ui` dependency, native window/FFI/GPU; no downloads | different — DOM/canvas is browser-only | different — egui/winit are external crates |
| ui | `pkg/tui` / `pkg/terminal`: runtime, `View<Msg>`, cell widgets, `VList`, input decoding | optional terminal packages and host; no package dependency added | different — ANSI/readline is manual | different — ratatui/crossterm are external crates |
| perf | `blood profile` / `blood bench` flags, `--save`/`--compare`, hardware counters | tooling commands, not program output | similar — browser/Bun profilers | similar — `cargo` profilers |
| perf | `std.perf.now_ns`, `heap_allocs`, `heap_bytes`, `buffer_copies`, `black_box` | values vary run to run and would break identical output | similar — `performance.now`, memory APIs | similar — `Instant`, allocators; no portable counters |
| perf | Poll/Uring/mmap/`SyncMode`/`caps_snapshot` OS facilities | OS/network/platform-specific and nondeterministic; needs host capabilities | similar — Node fs/net platform APIs | similar — `std::net`/`std::fs` platform APIs |
| ffi | `extern service`, `std.ffi.CStr`/`Ptr`, `@ptr` slices, C imports | needs a C library/toolchain and an FFI manifest | different — none built in | similar — `extern "C"`/libc FFI |
| ffi | `@export`, `@c_fn`, `@export("sym")`, C headers, callback safety | needs a C toolchain/ABI caller and an FFI manifest | different — none built in | similar — `#[no_mangle] extern "C"` |
| ffi | `abi.C`/`abi.Metal` derives, `@repr(C, uN)`, union shapes, headers | `abi` is a separate first-party package not added; `abi.C` is unavailable without it, and no downloads | different — none built in | similar — `repr(C)`/`repr(uN)`; Metal/WGSL external |
| ffi | `cdylib`/`staticlib`/`dylib`, `--emit-header`, Apple/iOS targets | needs C/Apple SDKs and the FFI package; cross-target tooling | different — none built in | similar — Cargo crate types; Apple targets need SDK |
| ffi | WebAssembly target, WASM host imports, `wasm-ld`, SIMD128 | needs the WebAssembly linker `wasm-ld` and a Wasm host | different — none built in | similar — `wasm32` target/toolchain |
| style | Tuned-kernel `// Kernel/Reference/Test` header | only for dedicated tuned SIMD kernels in their own files | different — no equivalent | different — no equivalent |
| traps | Runtime traps: `bounds_check`, `division_by_zero`, `integer_overflow`, `requires_violation`, assertion failure, budget/ownership traps | tour avoids aborting; checked `get`/`??` and `@overflow(wrap)` show the alternatives | different — silent/throw runtime errors | similar — panics/debug checks; safe Rust has no ownership traps |
| traps | Unseeded `Map`/`Set` HashDoS; `SecureMap` | tour uses `Map`/`Set` with trusted constant keys; `SecureMap` is not shown | similar — `Map`/`Set`; hash randomization is an implementation detail | different — `HashMap` is randomly seeded by default |
| std | `std.os` `args`/`print`/`env`/`Libc` | `Stdio`/`Env` are used directly; `Libc` is FFI-only and not in `Host` | similar — process/console | similar — `std::env`/`println!` |
| std | Byte-key maps (`Map<Vec<u8>, V>`/`index_of_slice`), `std.OrderedMap`, `std.SecureMap` | constant small keys use `Map`; not needed for the demo | similar — `Map`/typed arrays | similar — `BTreeMap`/`HashMap` |
| overview | `blood study`/`show`/`map`/`profile`/`bench`/`lint` etc. CLI verbs | developer CLI; this program is checked, linted, tested, and built by those verbs | similar — `bun`/`cargo` tooling | similar — `cargo` tooling |

### First-party packages (not shown)

The packages below are described in `blood guide packages`; all are optional separate packages
that would need a `Dep`/lock entry and, for many, downloads or platform support, so the single-file
tour does not add them: `arrow`, `cbor`, `config`, `csv`, `gguf`, `md`, `mermaid`, `msgpack`,
`parquet`, `pdf`, `proto`/`proto.gen`, `semver`, `toml`, `xml`, `yaml`; `brotli`, `lz4`, `snappy`,
`tar`, `xz`, `zip`; `bsqlite`/`bsqlite.cabi`, `kv`, `pg`, `redis`, `sql`/`sql.sqlite`/`sql.pg`;
`grpc`, `http`/`http.h3`/`http.tls`, `jsonrpc`, `jwt`, `quic`, `tls`/`tls.io`; `ansi`, `diff`,
`fuzzy`, `grammar`, `regex`, `syntax`, `tree_sitter`; `bitmap`, `blas`/`blas.cblas`, `cache`,
`decimal`, `graph`, `kmeans`, `math`/`math.tex`, `pool`, `ratelimit`, `rational`, `schedule`,
`sketch`, `trie`, `uint`; `bls`, `kzg`, `merkle`, `secp256k1`; `ui`/`ui.app`/`ui.desktop`/
`ui.terminal`/`ui.android`/`ui.web`/`ui.kit`/`ui.inbox`/`ui.authority`/`ui.doc`/`ui.handoff`/
`ui.render_plan`/`ui.tokens`, `tui`, `terminal`, `vt`, `pty`; `audio`/`audio.sfx`, `color`, `ffv1`,
`flac`, `gpu`, `image`/`image.cabi`, `materials`, `motion`, `noise`, `shader`, `svg`, `time`,
`timeline`; `abi`, `binfmt`, `blood_core`, `git`, `jni`, `log`/`log.otlp`, `metrics`, `objc`, `otel`,
`verify`, `walk`, `watch`/`watch.cabi`. (`verify` *is* used, but only as a test dependency; its
covered features are the property/seed rows above.)

## What Blood refuses

Every Blood error below was produced by running `blood check` on the snippet in a throwaway project
under `/tmp`; the Rust snippets were compiled with `rustc --edition 2024` in `/tmp`; the TypeScript
runtime results are Bun 1.4.5 results in `/tmp`. The remarks below about what `tsc --strict` would
report for these snippets were not tested.

### 1. Use after move (`use_after_move`)

```blood
namespace refuse

pub fn main() -> u8 {
    let v: Vec<u64> = [1]
    let w = v
    w.push(2)
    let _ = v.len()
    0
}
```

```text
[access] rejected use_after_move: use of moved value `v` (moved at expr 4) — `.clone()` `v` before moving it (refuse:refuse.main) at refuse.blood:7:13 (expr 10)
```

TypeScript: no ownership or move tracking, so `tsc --strict` accepts the equivalent;
Bun runs it with `w` and `v` aliasing the same array, so `w.push(2)` changes `v.length` (prints `2`,
exit 0). Rust refuses too — ``error[E0382]: borrow of moved value: `v` ``; the fix is `v.clone()`.

### 2. Unhandled failure (`unhandled_failure`)

```blood
namespace refuse

@derive(Copy)
pub struct TooBig { pub n: u64 }

priv fn checked(n: u64) -> u64 fails { TooBig } {
    if n > 10 { fail TooBig { n } }
    n
}

pub fn main() -> u8 {
    let _ = checked(20)
    0
}
```

```text
[check] rejected unhandled_failure: `refuse.checked` raises `refuse.TooBig`, which is not handled here — write `try ...`, or handle them with `catch` (refuse.main) at refuse.blood:12:13 (expr 1)
```

TypeScript: `tsc --strict` does not track thrown exceptions or effect rows; Bun throws
at runtime and exits 1 after printing `error: limit` (no stdout). Rust: has no checked failure row;
ignoring the `Result` compiles (`let _ = checked(20)` exits 0 with a dead-code warning in this
snippet), while using `?` would require a `Result` return.

### 3. Missing `needs` (`service_wiring`)

```blood
pub fn exists(path: str) -> bool {
    std.sys.Fs.exists(path)
}
pub fn main() -> u8 {
    let _ = exists("/tmp/x")
    0
}
```

```text
[check] rejected service_wiring: this call needs `std.sys.Fs`, which the enclosing definition does not hold — write `needs { std.sys.Fs }` on it, or provide it at the root (refuse.exists) at refuse.blood:4:5 (expr 0)
```

TypeScript: no capability or effect system; `tsc --strict` checks module imports and types, not host
effects. Bun runs `existsSync` with no declaration (prints `false`, exit 0). Rust:
no effect/capability declaration; `std::fs`/`Path::exists` compiles and runs without one.

### 4. Non-exhaustive match (`non_exhaustive_match`)

```blood
namespace refuse

@derive(Copy, Eq)
pub enum Color { Red, Green, Blue }

priv fn label(c: Color) -> str {
    match c {
        .Red => "red",
        .Green => "green",
    }
}

pub fn main() -> u8 {
    let _ = label(.Red)
    0
}
```

```text
[check] rejected non_exhaustive_match: no arm matches `Blue`; add an arm for each, or a `_ =>` arm (refuse.label) at refuse.blood:7:5 (expr 0)
```

TypeScript: `tsc --strict` reports the same shape when a function with a declared
non-`undefined` return type has a `switch` over a union that can fall off the end, and a `never`
assignment makes exhaustiveness explicit; it does not require a closed runtime enum. Bun's runtime
has no such check: the erased `switch` falls through and returns `undefined` (prints `undefined`,
exit 0). Rust refuses too — ``error[E0004]: non-exhaustive patterns: `Color::Blue` not covered``.

### 5. Writing through a read borrow (`cannot_mutate_immutable_borrow`)

```blood
priv fn bump(n: u64) -> u64 {
    n += 1
    n
}
```

```text
[check] rejected cannot_mutate_immutable_borrow: this parameter is a read borrow, so it cannot be written through: declare it `mut` in the signature (`mut x: T`) and pass `mut x` at every call site, or mutate an owned `x.clone()` (refuse.bump) at refuse.blood:4:5 (expr 2)
```

TypeScript: parameters are values for numbers and `tsc --strict` has no read-borrow restriction on
them; Bun runs the equivalent and `bump(1)` returns `2`, leaving the caller's `1`
(prints `2 1`, exit 0). Rust refuses too — ``error[E0594]: cannot assign to `*n`, which is behind a `&` reference``.

### 6. Moving out of a read parameter (`moved_read_param`)

```blood
priv fn steal(v: Vec<u64>) -> Vec<u64> {
    let w = v
    w
}
```

```text
[access] rejected moved_read_param: cannot move out of `w` because it borrows read parameter `v` (borrowed at expr 1); parameter 1 is a read borrow; its value is moved into an owned result here — write `move` on that parameter, or `.clone()` it (refuse:refuse.steal) at refuse.blood:5:5 (expr 2)
```

TypeScript: no ownership or move checking; `tsc --strict` accepts `const w = v` and
Bun aliases the array, so both lengths are `2` (prints `2 2`, exit 0). Rust refuses too —
``error[E0507]: cannot move out of `*v` which is behind a shared reference``.

### 7. Linear value not consumed (`linear_not_consumed`)

```blood
namespace refuse

pub linear struct Token { pub id: u64 }

pub fn make() -> u64 {
    let t = Token { id: 1 }
    0
}
```

```text
[access] rejected linear_not_consumed: linear value `t` must be consumed before scope exit; a `linear` value must be consumed exactly once: pass it on to the function that consumes it (`close(move x)`, `send(move x)`), or return it (refuse:refuse.make) at refuse.blood:6:13 (expr 1)
```

TypeScript: no linear types; `tsc --strict` does not track consumption, and Bun
collects `const t = { id: 1 }` (prints `1`, exit 0). Rust: no `linear` keyword; a local `Token` is
dropped normally (compiles, exit 0).

### 8. Live view blocks a write (`live_view`)

```blood
namespace refuse

pub fn demo() -> u64 {
    let v: Vec<u64> = [1, 2, 3]
    let first: view u64 = v[0]
    v.push(4)
    first.to_owned()
}
```

```text
[access] rejected live_view: cannot mutate or move `v` while a view of it is still live — finish the view or `.clone()` it (refuse:refuse.demo) at refuse.blood:6:5 (expr 10)
```

TypeScript: no borrow checker; `tsc --strict` accepts the alias, and in Bun `first` is
a copied number, so the array grows and it prints `1 4` (exit 0). Rust refuses too —
``error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable``.

### 9. Untyped literal (`untyped_literal`)

```blood
namespace refuse

pub fn pick() -> u64 {
    let x = 5
    0
}
```

```text
[check] rejected untyped_literal: type variable ?0 is still open here; its type came from the slot type: annotate that type (refuse.pick) at refuse.blood:4:13 (expr 1)
```

TypeScript: `tsc --strict` infers `number` for `let x = 5`; Bun prints `5` (exit 0).
Rust: integer literals have an `i32` fallback, so it compiles (exit 0).

### 10. Storing a closure (`second_class_closure`)

```blood
namespace refuse

pub fn demo() -> u64 {
    let f = { x => x + 1 }
    f(2)
}
```

```text
[check] unsupported closure: a closure is second-class: pass a closure literal directly as a call argument (such as `{ x => my_fn(x) }` or `{ (a) -> u64 => a + 1 }`) rather than storing a closure or passing a generic/effectful/fallible named `fn` directly; inside `fork { ... }`, move inline closure calls (such as `Shared.with` or `Shared.with_mutex`) into a named `fn` (refuse.demo) at refuse.blood:4:13 (expr 1)
```

TypeScript: closures are first-class; with a typed parameter `const f = (x: number) => x + 1`,
`tsc --strict` accepts it, while an unannotated `(x) => x + 1` triggers
`noImplicitAny`; Bun runs it and prints `3` (exit 0). Rust: first-class closures; `let f = |x: u64| x + 1`
compiles and runs (exit 0).

### 11. Returning an Arena slice (`region_escape_return`)

```blood
namespace refuse

pub fn leak() -> [u64] {
    provide { std.mem.Arena } {
        let xs: [u64] = std.slice.new(4, 7)
        xs
    }
}
```

```text
[access] rejected region_escape_return: a slice or view leaves the `Arena` block that supplies it: return an owned value (`.to_owned()` or `.clone()`), or keep the scan inside the block (refuse:refuse.leak) at refuse.blood:4:5 (expr 0)
```

TypeScript: no arena or region slices; `tsc --strict` accepts returning a fresh array (not run
here), and Bun prints `4` (exit 0). Rust: no lexically scoped arena slice type in std; returning
`vec![7; 4]` compiles and runs (exit 0).
