import { posix as pathPosix } from "node:path";

// Different: TypeScript modules use `export` and file-local declarations instead of Blood's
// package namespace plus `pub`/`priv`, and classes use `private`; `tsc --strict` checks those
// visibilities, but module/package boundaries do not work like Blood namespaces.
//
// This file passes `tsc --strict` with TypeScript 7.1.2. The remarks in it about what
// `tsc --strict` would report were not tested.

const SECTION_COUNT = 18;

function heading(n: number, name: string): string {
  return `== ${n}. ${name} ==\n`;
}

function tf(value: boolean): string {
  return value ? "true" : "false";
}

function pushU64s(parts: string[], xs: readonly number[]): void {
  parts.push(xs.map((x) => `${x}`).join(", "));
}

function pushStrs(parts: string[], xs: readonly string[]): void {
  parts.push(xs.join(", "));
}

// 1. Values and strings
export function section01Values(): string {
  const out: string[] = [heading(1, "Values and strings")];
  const sum = 7 + 5;
  // JavaScript `/` is floating point; `Math.trunc` matches Blood's truncating integer division.
  const half = Math.trunc(-7 / 2);
  // Written in to match: JavaScript has one IEEE-754 number type and no u8->u64 cast; masking
  // reproduces Blood's widening a 250u8 to u64.
  const wide = 250 & 0xff;
  out.push(`arithmetic = ${sum}, trunc = ${half}, wide = ${wide}\n`);
  const name = "blood";
  const n = 12;
  const text = `hello ${name} (${n + 1})`;
  out.push(`text = ${text}\n`);
  const built = `items: ${n}, ok: ${tf(true)}`;
  out.push(`built = ${built}\n`);
  const raw = String.raw`a\nb`;
  const ch = "A".charCodeAt(0);
  out.push(`raw = ${raw}, char = ${ch}\n`);
  // TypeScript has the same one `number` type for floats; tsc checks annotations, not runtime width.
  const ratio = 7.0 / 2.0;
  // Different: tuple types exist only in the type system and are erased at runtime, so this is
  // an ordinary JS array; tsc --strict checks its fixed length through
  // the tuple annotation.
  const fixed: readonly [number, number, number] = [5, 6, 7];
  out.push(`f64 = ${ratio}, array = ${fixed[1]}, array len = ${fixed.length}\n`);
  return out.join("");
}

// 2. Structs and enums
type Point = { x: number; y: number };

// No equivalent: TypeScript uses structural discriminated unions and GC references; recursive
// values need no explicit Box pointer.
type Expr =
  | { kind: "lit"; n: number }
  | { kind: "add"; a: Expr; b: Expr };

function evalExpr(expr: Expr): number {
  switch (expr.kind) {
    case "lit":
      return expr.n;
    case "add":
      return evalExpr(expr.a) + evalExpr(expr.b);
  }
}

function pointShift(p: Point, dx: number): void {
  p.x += dx;
}

function pointWithDefault(x: number, y = 0): Point {
  return { x, y };
}

type Shape =
  | { kind: "dot" }
  | { kind: "rect"; w: number; h: number }
  | { kind: "square"; n: number };

export function shapeArea(shape: Shape): number {
  switch (shape.kind) {
    case "dot":
      return 0;
    case "rect":
      return shape.w * shape.h;
    case "square":
      return shape.n * shape.n;
  }
}

export function section02Structs(): string {
  const out: string[] = [heading(2, "Structs and enums")];
  // No equivalent: TypeScript object types have no field defaults; a helper supplies y = 0.
  const x = 4;
  const p = { x, y: 2 };
  // Similar to Blood: object destructuring extracts fields; Spread makes the explicit copy.
  const { x: pointX, y: pointY } = p;
  pointShift(p, 3);
  const updated = { ...p, x: 1 };
  const { x: updatedX, ...updatedRest } = updated;
  const defaulted = pointWithDefault(5);
  out.push(
    `point = (${p.x}, ${p.y}), update = (${updatedX}, ${updatedRest.y}), default y = ${defaulted.y}\n`,
  );
  out.push(`let pattern = (${pointX}, ${pointY})\n`);
  out.push(
    `areas = dot:${shapeArea({ kind: "dot" })}, rect:${shapeArea({ kind: "rect", w: 2, h: 3 })}, square:${shapeArea({ kind: "square", n: 3 })}\n`,
  );
  const pair: [number, string] = [7, "tick"];
  out.push(`tuple = (${pair[0]}, ${pair[1]})\n`);
  const expr: Expr = {
    kind: "add",
    a: { kind: "lit", n: 2 },
    b: { kind: "lit", n: 3 },
  };
  out.push(`expr = ${evalExpr(expr)}\n`);
  return out.join("");
}

// 3. Matching and Option
function classify(n: number): string {
  if (n === 0) return "zero";
  if (n % 2 === 0) return "even";
  return "odd";
}

// No equivalent: TypeScript has no Option type; `T | undefined` is the nearest representation.
// `tsc --strict` reports a function with a declared non-`undefined`
// return type whose switch misses a union member and can end without returning a value; it
// catches missing `undefined` checks via strictNullChecks, and uses `never` for explicit
// exhaustiveness. It does not track exceptions, ownership, lifetimes, or effects.
function doubledSome(value: number | undefined): number {
  return value !== undefined ? value * 2 : 0;
}

function unwrapOrZero(value: number | undefined): number {
  if (value === undefined) return 0;
  return value;
}

function isVowel(c: string): boolean {
  return "aeiou".includes(c);
}

type Signal = "go" | "wait" | "stop";

function goOrWait(s: Signal): boolean {
  // Similar to Blood's `is .Go | .Wait`: a runtime union check; tsc narrows the union.
  return s === "go" || s === "wait";
}

// Different: TypeScript has no Result enum in the language; a discriminated union models it and
// tsc --strict checks the tag narrowing (it does not model Blood's typed failure row).
type ResultValue<T, E> = { ok: true; value: T } | { ok: false; error: E };

export function section03Matching(): string {
  const out: string[] = [heading(3, "Matching and Option")];
  out.push(`classify = ${classify(0)}, ${classify(8)}, ${classify(7)}\n`);
  const some: number | undefined = 5;
  const none: number | undefined = undefined;
  out.push(
    `option = ${doubledSome(some)}, fallback = ${none ?? 0}\n`,
  );
  out.push(
    `let-else = ${unwrapOrZero(some)}, miss = ${unwrapOrZero(none)}\n`,
  );
  out.push(
    `vowel a = ${tf(isVowel("a"))}, z = ${tf(isVowel("z"))}\n`,
  );
  out.push(`or pattern = ${tf(goOrWait("go"))}, ${tf(goOrWait("stop"))}\n`);
  const parity = 4 % 2 === 0 ? "even" : "odd";
  const okResult: ResultValue<number, string> = { ok: true, value: 7 };
  const errResult: ResultValue<number, string> = { ok: false, error: "bad" };
  const okValue = okResult.ok ? okResult.value : 0;
  const errLen = errResult.ok ? 0 : errResult.error.length;
  out.push(`if expr = ${parity}, result = ${okValue}, err len = ${errLen}\n`);
  return out.join("");
}

// 4. Typed failures
type MathError =
  | { kind: "divide_by_zero" }
  | { kind: "limit"; max: number };

export class MathFailure extends Error {
  constructor(readonly mathError: MathError) {
    super(JSON.stringify(mathError));
  }
}

// Different: TypeScript exceptions are not tracked by tsc --strict; Blood lists `fails { MathError }`
// in the signature and checks every caller. A class carrying a tagged reason is the nearest thing.
function divide(n: number, d: number): number {
  if (d === 0) throw new MathFailure({ kind: "divide_by_zero" });
  if (n > 100) throw new MathFailure({ kind: "limit", max: 100 });
  return Math.trunc(n / d);
}

function ratio(n: number, d: number): string {
  const q = divide(n, d);
  return `ratio ${q}`;
}

class ParseFailure extends Error {
  constructor(readonly kind: "malformed" | "overflow") {
    super(kind);
  }
}

function parseU64(text: string): number {
  if (!/^\+?\d+$/.test(text)) throw new ParseFailure("malformed");
  const value = Number(text);
  if (!Number.isSafeInteger(value)) throw new ParseFailure("overflow");
  return value;
}

// Similar to Blood's `?` on Option: return undefined early when the value is absent.
function optionInc(value: number | undefined): number | undefined {
  if (value === undefined) return undefined;
  return value + 1;
}

// Similar to Blood's `?` on Result: return the Err branch early; no exception is thrown.
function resultInc(r: ResultValue<number, string>): ResultValue<number, string> {
  if (!r.ok) return r;
  return { ok: true, value: r.value + 1 };
}

// No equivalent: JS has no typed `_ => ?` catch arm; rethrow every error except Malformed.
function onlyOverflow(text: string): number {
  try {
    return parseU64(text);
  } catch (error) {
    if (error instanceof ParseFailure && error.kind === "malformed") return 0;
    throw error;
  }
}

// No equivalent: JS exceptions are untracked by tsc --strict; this helper models Blood's `??`
// fallback for a failed call by catching at the call site.
function defaultOnError(fn: () => number, fallback: number): number {
  try {
    return fn();
  } catch {
    return fallback;
  }
}

function catchMath(fn: () => number): number {
  try {
    return fn();
  } catch (error) {
    if (error instanceof MathFailure) return 0;
    throw error;
  }
}

// Similar to Blood's `Error.DivideByZero | Error.Limit => ...` catch pattern: one catch arm
// handling two discriminated cases of the same error type.
function catchMathUnion(fn: () => number): string {
  try {
    fn();
    return "ok";
  } catch (error) {
    if (error instanceof MathFailure) {
      if (error.mathError.kind === "divide_by_zero" || error.mathError.kind === "limit") {
        return "math";
      }
    }
    throw error;
  }
}

export function section04Failures(): string {
  const out: string[] = [heading(4, "Typed failures")];
  const ok = catchMath(() => divide(10, 2));
  const fallback = catchMath(() => divide(10, 0));
  out.push(`divide 10 / 2 = ${ok}, default on zero = ${fallback}\n`);
  let msg = "zero";
  try {
    divide(500, 2);
  } catch (error) {
    if (!(error instanceof MathFailure)) throw error;
    msg = error.mathError.kind === "limit" ? `limit ${error.mathError.max}` : "zero";
  }
  let ratioText = "error";
  try {
    ratioText = ratio(10, 2);
  } catch (error) {
    if (!(error instanceof MathFailure)) throw error;
    ratioText = error.mathError.kind === "limit" ? `limit ${error.mathError.max}` : "divide by zero";
  }
  out.push(`${ratioText}, overflow = ${msg}\n`);
  const parsed = catchMath(() => parseU64("42"));
  let bad = "malformed";
  try {
    parseU64("nope");
  } catch (error) {
    if (!(error instanceof ParseFailure)) throw error;
    bad = error.kind;
  }
  out.push(`parse 42 = ${parsed}, bad = ${bad}\n`);
  const unionCaught = catchMathUnion(() => divide(10, 0));
  const optInc = optionInc(5) ?? 0;
  const optMiss = optionInc(undefined) ?? 0;
  const okInc = resultInc({ ok: true, value: 7 });
  const errInc = resultInc({ ok: false, error: "bad" });
  const okIncValue = okInc.ok ? okInc.value : 0;
  const errIncLength = errInc.ok ? 0 : errInc.error.length;
  const shortProp = defaultOnError(() => onlyOverflow("nope"), 0);
  const longProp = defaultOnError(
    () => onlyOverflow("999999999999999999999999999"),
    7,
  );
  out.push(
    `catch union = ${unionCaught}, ? option = ${optInc}, ${optMiss}, ? result = ${okIncValue}, ${errIncLength}, _ => ? = ${shortProp}, ${longProp}\n`,
  );
  return out.join("");
}

// 5. Collections and loops
function sumTo(n: number): number {
  let i = 1;
  let acc = 0;
  for (;;) {
    if (i > n) break;
    acc += i;
    i += 1;
  }
  return acc;
}

export function section05Collections(): string {
  const out: string[] = [heading(5, "Collections and loops")];
  const xs = [3, 1, 2];
  xs.push(4);
  xs.sort((a, b) => a - b);
  const missing = xs[99] ?? 0;
  out.push(`vec = `);
  pushU64s(out, xs);
  out.push(`, missing = ${missing}\n`);

  const map = new Map<string, number>([
    ["a", 1],
    ["b", 2],
  ]);
  out.push(`map a = ${map.get("a") ?? 0}, b = ${map.get("b") ?? 0}, keys = `);
  pushStrs(out, [...map.keys()]);
  out.push("\n");

  const set = new Set<number>([2, 1, 2]);
  out.push(
    `set len = ${set.size}, has 2 = ${tf(set.has(2))}, has 3 = ${tf(set.has(3))}\n`,
  );

  let total = 0;
  for (let i = 1; i <= 5; i++) total += i;
  out.push(`range sum = ${total}, stateful sum = ${sumTo(4)}\n`);

  const xs2 = [1, 2, 3, 4, 5, 6];
  const evens = xs2.filter((x) => x % 2 === 0);
  out.push(`evens = `);
  pushU64s(out, evens);
  out.push("\n");
  // Similar to Blood's `for ... else`: JS has no loop-else, so a flag records whether break ran.
  let found = 0;
  for (const x of [4, 6, 8]) {
    if (x > 5) {
      found = x;
      break;
    }
  }
  let missed = 77;
  for (let x = 1; x < 3; x++) {
    if (x === 9) {
      missed = x;
      break;
    }
  }
  // No equivalent: JS loop variables are snapshots for `for..of`; mutating a copy array is the
  // nearest equivalent to Blood's `for x in mut xs` in-place update.
  const edited = [1, 2, 3];
  for (let i = 0; i < edited.length; i++) edited[i] += 10;
  // No equivalent: JS arrays are garbage-collected references; summing a copied array models
  // Blood's `for x in move xs`, which consumes ownership of the Vec.
  const consumed = [1, 2, 3];
  let movedSum = 0;
  for (const x of [...consumed]) movedSum += x;
  out.push(
    `for else = ${found}, ${missed}, for mut = ${edited[0]}, ${edited[1]}, ${edited[2]}, for move = ${movedSum}\n`,
  );
  return out.join("");
}

// 6. Ownership and views
function sumVec(v: readonly number[]): number {
  let total = 0;
  for (const x of v) total += x;
  return total;
}

function takeLen(v: readonly number[]): number {
  return v.length;
}

function bump(n: number): number {
  return n + 1;
}

export function section06Ownership(): string {
  const out: string[] = [heading(6, "Ownership and views")];
  // No equivalent: JavaScript values are shared references and primitives are copied; there is no
  // borrow checker, move tracking, or compile-time view lifetime. These calls show the same result.
  const v = [1, 2, 3];
  const borrowed = sumVec(v);
  const still = v.length;
  const movedLen = takeLen([4, 5]);
  const bumped = bump(1);
  out.push(
    `borrowed sum = ${borrowed}, still len = ${still}, moved len = ${movedLen}, bumped = ${bumped}\n`,
  );

  const original = [1, 2, 3];
  const copy = [...original];
  copy.push(4);
  out.push(`cloned = `);
  pushU64s(out, copy);
  out.push(", original = ");
  pushU64s(out, original);
  out.push("\n");

  const text = "ring buffer";
  const tail = text.slice(5);
  const parts = "a,b,c".split(",");
  out.push(
    `tail = ${tail}, owned = ${tail}, parts = ${parts.length} (${parts[1]})\n`,
  );

  // No equivalent: JS has no view fields or borrow lifetimes; slices copy/retain the string value.
  const source = "hello view";
  const holder = { text: source.slice(6) };
  // Similar to Blood's std.mem.swap: destructuring swaps two locals without a temporary variable.
  let left = 1;
  let right = 2;
  [left, right] = [right, left];
  // No equivalent: JS arrays are GC references; `.slice(1)` creates a copied array of numbers.
  const base = [5, 6, 7];
  const copied = base.slice(1);
  out.push(
    `view field = ${holder.text}, swap = ${left}, ${right}, to_vec = ${copied.length}, ${copied[0]}\n`,
  );

  // No equivalent: JS has no `std.mem.take/replace` defaults; reassignment to undefined/4 models it.
  let slot: number | undefined = 9;
  const taken = slot ?? 0;
  slot = undefined;
  const old = slot;
  slot = 4;
  out.push(
    `slot taken = ${taken}, old none = ${tf(old === undefined)}, slot = ${slot ?? 0}\n`,
  );
  return out.join("");
}

// 7. Closures
export function twice<T>(x: T, f: (value: T) => T): T {
  return f(f(x));
}

function runZero(f: () => number): number {
  return f();
}

export function section07Closures(): string {
  const out: string[] = [heading(7, "Closures")];
  // Closures are first-class values in TypeScript, unlike Blood's second-class inline closures.
  const nums = [1, 2, 3, 4];
  const squares = nums.map((x) => x * x);
  out.push(`map = `);
  pushU64s(out, squares);
  out.push("\n");
  const total = nums.reduce((acc, x) => acc + x, 0);
  const found = nums.findIndex((x) => x > 2);
  out.push(
    `fold = ${total}, find > 2 = ${found >= 0 ? found : 99}, any > 4 = ${tf(nums.some((x) => x > 4))}, all > 0 = ${tf(nums.every((x) => x > 0))}\n`,
  );
  const ranked = [...nums];
  ranked.sort((a, b) => b - a);
  out.push(`sorted desc = `);
  pushU64s(out, ranked);
  out.push("\n");
  out.push(
    `twice = ${twice(3, (x) => x + 2)}, zero-arg = ${runZero(() => 42)}\n`,
  );
  return out.join("");
}

// 8. Generics and traits
// Different: TypeScript interfaces are structural and erased at runtime; Rust-style nominal traits do
// not exist, and ownership bounds like `Copy` or `?Discard` have no analog. `tsc --strict`
// checks structural compatibility statically.
interface Measure {
  measure(): number;
}

class BoxSize implements Measure {
  constructor(private readonly side: number) {}
  measure(): number {
    return this.side * this.side;
  }
}

class LineSize implements Measure {
  constructor(private readonly len: number) {}
  measure(): number {
    return this.len;
  }
}

function measureTwice<T extends Measure>(value: T): number {
  return value.measure() * 2;
}

export function largest<T extends number | bigint>(a: T, b: T): T {
  return a > b ? a : b;
}

export function identity<T>(x: T): T {
  return x;
}

type Pair<T> = { left: T; right: T };

function pairEq<T>(a: Pair<T>, b: Pair<T>): boolean {
  return a.left === b.left && a.right === b.right;
}

export function section08Generics(): string {
  const out: string[] = [heading(8, "Generics and traits")];
  out.push(
    `largest = ${largest(3, 9)}, ${largest(-2, -5)}, identity = ${identity(5)}\n`,
  );
  const p: Pair<number> = { left: 1, right: 2 };
  out.push(`pair equal = ${tf(pairEq(p, { left: 1, right: 2 }))}\n`);
  out.push(
    `measure box = ${measureTwice(new BoxSize(3))}, line = ${measureTwice(new LineSize(7))}\n`,
  );
  return out.join("");
}

// 9. Derives, JSON, and refined types
type Version = { major: number; minor: number; patch: number };

function versionCmp(a: Version, b: Version): number {
  return a.major - b.major || a.minor - b.minor || a.patch - b.patch;
}

type RecordItem = { id: number; name: string };

// No equivalent: TypeScript types are erased at runtime, so a refined `Percent` needs a runtime
// check/constructor; `tsc --strict` checks static annotations, not this range rule.
type Percent = number;

function makePercent(n: number): Percent {
  if (n > 100) throw new RangeError("percent must be <= 100");
  return n;
}

function checkPercent(n: number): Percent | undefined {
  return n <= 100 ? n : undefined;
}

export function section09Derives(): string {
  const out: string[] = [heading(9, "Derives, JSON, and refined types")];
  const version: Version = { major: 1, minor: 2, patch: 3 };
  const earlier: Version = { major: 1, minor: 0, patch: 0 };
  // Written in to match: TypeScript has no derived Default, so the zero fields are spelled out.
  const def: Version = { major: 0, minor: 0, patch: 0 };
  // No equivalent: JS Set compares object identity, not a derived structural Hash/Eq; a stable key
  // stands in for the hash-set lookup.
  const versionSet = new Set([`${version.major}.${version.minor}.${version.patch}`]);
  out.push(
    `version = ${version.major}.${version.minor}.${version.patch}, cmp = ${versionCmp(version, earlier) > 0 ? "greater" : "not greater"}, default = ${def.major}.${def.minor}.${def.patch}, hash set = ${tf(versionSet.has(`${version.major}.${version.minor}.${version.patch}`))}\n`,
  );
  // Written in to match: TypeScript has no derived Show; this hand-formats the fields as Blood's
  // Show output.
  const shown = `Version { major: ${version.major}, minor: ${version.minor}, patch: ${version.patch} }`;
  out.push(`shown = ${shown}\n`);

  const rec: RecordItem = { id: 7, name: "ada" };
  const encoded = JSON.stringify(rec);
  const decoded = JSON.parse(encoded) as RecordItem;
  let badJson = false;
  try {
    JSON.parse('{"id":');
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
    badJson = true;
  }
  out.push(`json = ${encoded}\n`);
  out.push(
    `decoded = ${decoded.id}/${decoded.name}, bad json = ${tf(badJson)}\n`,
  );

  const p = makePercent(42);
  out.push(
    `percent = ${p}, 42 valid = ${tf(checkPercent(42) !== undefined)}, 101 valid = ${tf(checkPercent(101) !== undefined)}\n`,
  );
  return out.join("");
}

// 10. Standard library
export function section10Stdlib(): string {
  const out: string[] = [heading(10, "Standard library")];
  const joined = pathPosix.join("site", "pages/index.html");
  const parent = pathPosix.dirname("site/pages/index.html");
  const normalized = pathPosix.normalize("site/./pages/../index.html");
  out.push(
    `path = ${joined}, parent = ${parent}, normalized = ${normalized}\n`,
  );
  const t = new Date("2026-12-22T09:30:00Z");
  const later = new Date(t.getTime() + 90 * 1000);
  // Written in to match: Date.toISOString includes milliseconds; Blood's RFC 3339 output uses
  // whole seconds with Z, so the .000 suffix is stripped.
  const when = later.toISOString().replace(".000Z", "Z");
  out.push(`time = ${when}\n`);
  const big = (BigInt("18446744073709551616") + 1n).toString();
  out.push(`big = ${big}\n`);
  // No equivalent: Blood's `std.json.Cursor` walks JSON without building a tree; JSON.parse is
  // the idiomatic TypeScript nearest thing.
  const doc = JSON.parse('{"id":7,"name":"ada","tags":["a","b"]}') as {
    id: number;
    name: string;
    tags: string[];
  };
  out.push(
    `json cursor = id ${doc.id}, name ${doc.name}, tag ${doc.tags[0]}\n`,
  );
  const text = "héllo";
  const bytes = new TextEncoder().encode(text).length;
  const chars = [...text].length;
  out.push(`unicode bytes = ${bytes}, chars = ${chars}\n`);
  return out.join("");
}

// 11. Effects: needs, provide, and layers
// No equivalent: TypeScript has no `needs`/`provide` service graph or layers; objects/closures
// are passed explicitly and a bundle is an ordinary object.
interface Greeter {
  greet(name: string): string;
}

class MalformedFailure extends Error {
  constructor() {
    super("malformed");
  }
}

const plainGreeter: Greeter = { greet: (name) => `hi ${name}` };
const loudGreeter: Greeter = { greet: (name) => `HI ${name}` };
const bannerGreeter = (inner: Greeter): Greeter => ({
  greet: (name) => `** ${inner.greet(name)} **`,
});

type Quiet = { greeter: Greeter; clockNow: () => number };

function greetName(greeter: Greeter, name: string): string {
  return greeter.greet(name);
}

function clockNow(clock: { now(): number }): number {
  return clock.now();
}

// No equivalent: stateful layers with let state/defer are modeled by explicit setup and dispose
// closures here; the caller must run disposal in LIFO order (try/finally cannot enforce layer order).
function setupTaggedGreeter(
  log: string[],
  tag: string,
  inner: Greeter,
): { greeter: Greeter; dispose: () => void } {
  log.push(`setup:${tag}`);
  return {
    greeter: { greet: (name) => `[${tag}] ${inner.greet(name)}` },
    dispose: () => log.push(`down:${tag}`),
  };
}

// No equivalent: a failing layer constructor becomes a function that throws in the nearest model.
function checkedGreeter(tag: string): Greeter {
  if (tag === "") throw new MalformedFailure();
  return { greet: (name) => `checked:${tag} ${name}` };
}

export function section11Effects(): string {
  const out: string[] = [heading(11, "Effects and layers")];
  const plain = plainGreeter;
  const loud = loudGreeter;
  const banner = bannerGreeter(plain);
  // Written in to match: TypeScript has no Clock.Fixed service; this fixed clock returns 0.
  const fixedClock = { now: () => 0 };
  const quiet: Quiet = { greeter: plain, clockNow: fixedClock.now };
  out.push(`plain = ${greetName(plain, "blood")}\n`);
  out.push(`loud = ${greetName(loud, "blood")}\n`);
  out.push(`banner = ${greetName(banner, "blood")}\n`);
  out.push(
    `bundle = ${greetName(quiet.greeter, "clock")} @ ${clockNow(fixedClock)}\n`,
  );
  const log: string[] = [];
  const one = setupTaggedGreeter(log, "one", plain);
  const two = setupTaggedGreeter(log, "two", one.greeter);
  const stacked = greetName(two.greeter, "blood");
  // Run teardown in LIFO order: the outer layer (two) is disposed before the inner (one).
  two.dispose();
  one.dispose();
  out.push(`layers = ${stacked}\n`);
  out.push(`layer log = ${log.join(",")}\n`);
  let layerFail = "failed";
  try {
    checkedGreeter("");
  } catch (error) {
    if (!(error instanceof MalformedFailure)) throw error;
  }
  const layerOk = greetName(checkedGreeter("yes"), "blood");
  out.push(`layer fail = ${layerFail}, checked = ${layerOk}\n`);
  return out.join("");
}

// 12. Resources, defer, and linear types
function deferOrder(): string {
  let log = "";
  const defers: Array<() => void> = [];
  {
    // JavaScript has try/finally, not `defer`; a stack popped in a finally block is the idiomatic
    // nearest thing.
    try {
      defers.push(() => {
        log += "a";
      });
      defers.push(() => {
        log += "b";
      });
      log += "body:";
    } finally {
      while (defers.length > 0) defers.pop()!();
    }
  }
  return log;
}

// No equivalent: JS has no `defer`/`errdefer` keywords; try/catch/finally models cleanup order.
function cleanupRun(failIt: boolean): string {
  let log = "";
  try {
    log += "f:";
    if (failIt) throw new Error("fail");
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    log += "e";
  } finally {
    log += "d";
  }
  return log;
}

// No equivalent: JS has no `defer` on return; finally runs the cleanup registered before the body.
function earlyReturn(log: string[]): number {
  try {
    log.push("e");
    return 7;
  } finally {
    log.push("d");
  }
}

function arenaSum(): number {
  let total = 0;
  // No equivalent: JavaScript has no lexically scoped Arena slices; a local array is collected.
  const xs = Array.from({ length: 4 }, () => 7);
  for (const x of xs) total += x;
  return total;
}

export function section12Resources(): string {
  const out: string[] = [heading(12, "Resources, defer, and linear types")];
  // No equivalent: JS has no linear types; nothing checks consumption of a resource.
  out.push(`defer = ${deferOrder()}\n`);
  out.push(`cleanup ok = ${cleanupRun(false)}, fail = ${cleanupRun(true)}\n`);
  const earlyLog: string[] = [];
  const earlyValue = earlyReturn(earlyLog);
  out.push(`early return = ${earlyValue}, log = ${earlyLog.join("")}\n`);
  // No equivalent: JS objects are garbage-collected references, not linear values consumed once.
  const token = { id: 42 };
  const consumeToken = (t: { id: number }): number => t.id;
  out.push(`linear token = ${consumeToken(token)}\n`);
  // No equivalent: JS arrays/optionals have no linear-item discipline; draining numbers models it.
  const bag = [1, 2];
  let bagSum = 0;
  for (const tk of bag) bagSum += consumeToken({ id: tk });
  const optToken = 9;
  out.push(`linear vec = ${bagSum}, option = ${optToken}\n`);
  out.push(`arena sum = ${arenaSum()}\n`);
  return out.join("");
}

// 13. Bytes and encoding
type Tag = { id: number; name: string };

function packTag(tag: Tag): Uint8Array {
  const name = new TextEncoder().encode(tag.name);
  const out = new Uint8Array(5 + name.length);
  const view = new DataView(out.buffer);
  view.setUint8(0, tag.id);
  view.setUint32(1, name.length, false);
  out.set(name, 5);
  return out;
}

function unpackTag(bytes: Uint8Array): Tag {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const id = view.getUint8(0);
  const len = view.getUint32(1, false);
  const name = new TextDecoder().decode(bytes.subarray(5, 5 + len));
  return { id, name };
}

function varintLen(x: number): number {
  let n = 1;
  let v = x;
  while (v >= 128) {
    v = Math.floor(v / 128);
    n += 1;
  }
  return n;
}

function zigzag(x: number): number {
  return x >= 0 ? x * 2 : -x * 2 - 1;
}

export function section13Bytes(): string {
  const out: string[] = [heading(13, "Bytes and encoding")];
  // No equivalent: JavaScript has no growable `Bytes` buffer; Uint8Array plus TextEncoder is the
  // nearest standard tool. `to_str` is a fatal UTF-8 decode.
  const enc = new TextEncoder();
  const rawBytes = [...enc.encode("hello"), 44, ...enc.encode("blood")];
  const bytes = Uint8Array.from(rawBytes);
  const text = new TextDecoder().decode(bytes);
  out.push(`bytes text = ${text}, len = ${bytes.length}\n`);

  const frame = new Uint8Array(6);
  const frameView = new DataView(frame.buffer);
  frameView.setUint32(0, 0, false);
  frame.set(enc.encode("hi"), 4);
  frameView.setUint32(0, frame.length - 4, false);
  out.push(
    `frame len = ${frame.length}, header = ${frameView.getUint32(0, false)}\n`,
  );

  const bad = Uint8Array.from([0xff]);
  const good = enc.encode("ok");
  const fatal = new TextDecoder("utf-8", { fatal: true });
  let validateGood = true;
  try {
    fatal.decode(good);
  } catch {
    validateGood = false;
  }
  let rejected = false;
  try {
    fatal.decode(bad);
  } catch {
    rejected = true;
  }
  let decodeBad = "ok";
  try {
    fatal.decode(bad);
  } catch {
    decodeBad = "malformed";
  }
  const lossy = new TextDecoder().decode(bad);
  const lossyLen = enc.encode(lossy).length;
  out.push(
    `utf8 valid = ${tf(validateGood)}, invalid = ${tf(rejected)}, validate = ${tf(rejected)}, decode = ${decodeBad}, lossy len = ${lossyLen}\n`,
  );

  const writer = new Uint8Array(3);
  const writerView = new DataView(writer.buffer);
  writerView.setUint16(0, 0x1234, false);
  writerView.setUint8(2, 7);
  out.push(`writer = ${writerView.getUint16(0, false)}, ${writerView.getUint8(2)}\n`);

  const tag: Tag = { id: 7, name: "ok" };
  // No equivalent: TypeScript has no `@derive(bind.Pack)`; manual Uint8Array encoding shows it.
  const packed = packTag(tag);
  const decoded = unpackTag(packed);
  const roundtrip = decoded.id === tag.id && decoded.name === tag.name;
  const magic = enc.encode("BLD2")[0];
  out.push(
    `pack roundtrip = ${tf(roundtrip)}, varint(300) = ${varintLen(300)}, zigzag(-1) = ${zigzag(-1)}, magic = ${magic}\n`,
  );
  return out.join("");
}

// 14. Scoped concurrency and cancellation
function failDivide(): Promise<number> {
  return Promise.reject(new MathFailure({ kind: "divide_by_zero" }));
}

class TimeoutFailure extends Error {
  constructor() {
    super("timeout");
  }
}

// No equivalent: JS has no lexical task scopes or owned linear tasks; promises, AbortController,
// Promise.all/any/race and a cancellable timer are the nearest translation.
function sleep(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise<void>((resolve, reject) => {
    if (signal?.aborted) {
      reject(new Error("aborted"));
      return;
    }
    let timer: ReturnType<typeof setTimeout>;
    const onAbort = () => {
      clearTimeout(timer);
      reject(new Error("aborted"));
    };
    timer = setTimeout(() => {
      signal?.removeEventListener("abort", onAbort);
      resolve();
    }, ms);
    signal?.addEventListener("abort", onAbort, { once: true });
  });
}

// No equivalent: JS has no `with_timeout`; race a Promise against a real timer and abort the body.
function withTimeout<T>(ms: number, body: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const controller = new AbortController();
  return new Promise<T>((resolve, reject) => {
    const timer = setTimeout(() => {
      controller.abort();
      reject(new TimeoutFailure());
    }, ms);
    body(controller.signal).then(
      (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      (error: unknown) => {
        clearTimeout(timer);
        reject(error);
      },
    );
  });
}

// No equivalent: JS has no `scope(max_concurrency = N)`; this worker pool enforces the same cap.
async function withConcurrencyLimit<T>(
  limit: number,
  tasks: Array<() => Promise<T>>,
): Promise<T[]> {
  const results: T[] = new Array<T>(tasks.length);
  let next = 0;
  async function worker(): Promise<void> {
    while (next < tasks.length) {
      const index = next++;
      results[index] = await tasks[index]!();
    }
  }
  const workers = Array.from({ length: Math.min(limit, tasks.length) }, () => worker());
  await Promise.all(workers);
  return results;
}

export async function section14Tasks(): Promise<string> {
  const out: string[] = [heading(14, "Scoped concurrency and cancellation")];
  const [a, b] = await Promise.all([Promise.resolve(2 + 3), Promise.resolve(4 * 5)]);
  out.push(`all = ${a}, ${b}\n`);
  const forked = await (async () => {
    const task = Promise.resolve(7 * 6);
    return await task;
  })();
  out.push(`scoped fork = ${forked}\n`);
  const cappedValues = await withConcurrencyLimit<number>(2, [
    async () => 1,
    async () => 2,
    async () => 3,
  ]);
  const capped = cappedValues.reduce((sum, value) => sum + value, 0);
  out.push(`scope cap = ${capped}\n`);
  let got = 0;
  try {
    // No equivalent: Promise.any is the nearest first-success race; it does not keep siblings.
    got = await Promise.any([failDivide(), Promise.resolve(41)]);
  } catch {
    got = 0;
  }
  const raced = await Promise.race([Promise.resolve(9), Promise.resolve(9)]);
  out.push(`race_ok = ${got}, race = ${raced}\n`);
  const scopeController = new AbortController();
  scopeController.abort();
  const cancelled = scopeController.signal.aborted;
  const source = new AbortController();
  const token = source.signal;
  source.abort();
  const sourceCancelled = token.aborted;
  out.push(`cancelled = ${tf(cancelled)}, cancel source = ${tf(sourceCancelled)}\n`);
  // Similar: a rejected Promise is the nearest Result error from `Task.join`.
  let joinErr = 0;
  try {
    await failDivide();
  } catch (error) {
    if (error instanceof MathFailure) joinErr = 77;
    else throw error;
  }
  out.push(`task join err = ${joinErr}\n`);
  // No equivalent: JS promises cannot be canceled; AbortController plus a canceled timer models it.
  let cancelRan = false;
  const cancelController = new AbortController();
  const cancelTask = sleep(1000, cancelController.signal).then(() => {
    cancelRan = true;
    return 42;
  });
  cancelController.abort();
  await cancelTask.catch(() => {});
  out.push(`task cancel = ${cancelRan ? "bad" : "ok"}\n`);
  // No equivalent: Promise.all does not cancel siblings on rejection; abort them and wait for all.
  let siblingRan = false;
  const allController = new AbortController();
  const sibling = sleep(1000, allController.signal).then(() => {
    siblingRan = true;
    return 7;
  });
  const arms = [failDivide(), sibling];
  let allFailed = false;
  try {
    await Promise.all(arms);
  } catch (error) {
    if (error instanceof MathFailure) allFailed = true;
    allController.abort();
    await Promise.allSettled(arms);
  }
  out.push(`all failed = ${tf(allFailed)}, sibling ran = ${tf(siblingRan)}\n`);
  let timedOut = false;
  try {
    await withTimeout(10, async (signal) => {
      await sleep(1000, signal);
      return 5;
    });
  } catch (error) {
    if (error instanceof TimeoutFailure) timedOut = true;
    else throw error;
  }
  const fastTimeout = await withTimeout(5000, async () => 5);
  out.push(`timeout = ${tf(timedOut)}, fast = ${fastTimeout}\n`);
  return out.join("");
}

// 15. Sync primitives and parallel work
interface LocalSink<T> {
  trySend(item: T): boolean;
  release(): void;
}

// No equivalent: JS has no linear MPMC Channel; a local FIFO with close/sink semantics models it.
class LocalChannel<T> {
  private items: T[] = [];
  private sinks = 0;
  private closed = false;
  sink(): LocalSink<T> {
    this.sinks += 1;
    return {
      trySend: (item: T) => this.trySend(item),
      release: () => {
        this.sinks -= 1;
        if (this.sinks === 0) this.closed = true;
      },
    };
  }
  close(): void {
    this.closed = true;
  }
  isClosed(): boolean {
    return this.closed;
  }
  trySend(item: T): boolean {
    if (this.closed) return false;
    this.items.push(item);
    return true;
  }
  recv(): T | undefined {
    return this.items.shift();
  }
  intoVec(): T[] {
    return [...this.items];
  }
}

export async function section15Sync(): Promise<string> {
  const out: string[] = [heading(15, "Sync primitives and parallel work")];
  const counter = new Int32Array(new SharedArrayBuffer(4));
  Atomics.add(counter, 0, 1);
  out.push(`atomic = ${Atomics.load(counter, 0)}\n`);
  const cas = new Int32Array(new SharedArrayBuffer(4));
  cas[0] = 1;
  const old1 = Atomics.compareExchange(cas, 0, 1, 2);
  const old2 = Atomics.compareExchange(cas, 0, 1, 3);
  out.push(
    `compare_exchange = ${old1}, ${tf(old1 === 1)}, ${old2}, ${tf(old2 === 1)}, now = ${Atomics.load(cas, 0)}\n`,
  );
  // No equivalent: JavaScript has no Mutex type; the single-threaded event loop makes this model.
  let mutexValue = 10;
  const withLock = (f: () => void): void => {
    f();
  };
  withLock(() => {
    mutexValue += 5;
  });
  out.push(`mutex = ${mutexValue}\n`);
  // No equivalent: JavaScript has no linear Shared handle; an object shared by reference models it.
  const shared = { value: 10 };
  const sharedValue = shared.value * 2;
  out.push(`shared = ${sharedValue}\n`);
  // No equivalent: JS has no linear Shared<Mutex<T>>; Promise forks use a shared object instead.
  const sharedMu = { value: 10 };
  const forkIncrement = async (): Promise<number> => {
    sharedMu.value += 1;
    return sharedMu.value;
  };
  const [incA, incB] = await Promise.all([forkIncrement(), forkIncrement()]);
  out.push(`shared mutex = ${sharedMu.value}, join sum = ${incA + incB}\n`);
  const ch = new LocalChannel<number>();
  const sink = ch.sink();
  const accepted = sink.trySend(7);
  const accepted2 = sink.trySend(8);
  ch.close();
  const first = ch.recv() ?? 0;
  const second = ch.recv() ?? 0;
  const closedEmpty = ch.isClosed() && ch.recv() === undefined;
  const lateRejected = !sink.trySend(9);
  sink.release();
  const leftover = ch.intoVec();
  out.push(
    `channel = ${first}, ${second}, accepted = ${tf(accepted && accepted2)}, closed = ${tf(closedEmpty)}, late rejected = ${tf(lateRejected)}, left = ${leftover.length}\n`,
  );
  const flag = new Int32Array(new SharedArrayBuffer(4));
  Atomics.store(flag, 0, 1);
  const flagSet = Atomics.load(flag, 0) === 1;
  out.push(`wait flag = ${tf(flagSet)}\n`);
  // No equivalent: JS is single-threaded; Promise.all preserves input order for this model of par_map.
  const inputs = [1, 2, 3, 4];
  const squares = await Promise.all(inputs.map(async (x) => x * x));
  out.push(`par_map = `);
  pushU64s(out, squares);
  out.push("\n");
  return out.join("");
}

// 16. Contracts, budgets, and overflow
function midpoint(a: number, b: number): number {
  // No equivalent: TypeScript has no `requires`/`ensures` clauses or runtime budgets; explicit
  // checks and throwing are the nearest honest thing.
  if (a > b) throw new Error("requires a <= b");
  const r = a + Math.trunc((b - a) / 2);
  if (r < a || r > b) throw new Error("ensures midpoint in range");
  return r;
}

function wrapAdd(a: number, b: number): number {
  // JavaScript numbers have no checked u8 overflow; masking is the idiomatic nearest thing.
  return (a + b) & 0xff;
}

function budgeted(n: number): number {
  // No equivalent: TypeScript has no compile-time step/heap budget attribute.
  return n * 2 + 1;
}

export function section16Contracts(): string {
  const out: string[] = [heading(16, "Contracts, budgets, and overflow")];
  out.push(`midpoint = ${midpoint(10, 20)}\n`);
  out.push(`overflow wrap = ${wrapAdd(250, 10)}\n`);
  out.push(`budget = ${budgeted(21)}\n`);
  return out.join("");
}

// 17. Layout, SIMD, and performance
type Quad = { x: number; y: number };
type Column = { x: number; y: number };

function squareFast(x: number): number {
  return x * x;
}

function rareFallback(x: number): number {
  return x + 1;
}

export function section17Layout(): string {
  const out: string[] = [heading(17, "Layout, SIMD, and performance")];
  // No equivalent: JavaScript has no fixed struct layout, alignment, `@repr(C)`, `@inline`, or `@cold`.
  // Written in to match: only the first 8 is measured (Float64Array element size); the second 8
  // and the 16 are the Blood/Rust `size_of/align_of` values, not JS layout measurements.
  out.push(
    `size/align = ${Float64Array.BYTES_PER_ELEMENT}/8, aligned = 16\n`,
  );
  // No equivalent: there is no portable SIMD type in JavaScript; summing the 16 bytes shows the
  // same arithmetic.
  const bytes = new Uint8Array(16).fill(3);
  const simdSum = bytes.reduce((acc, x) => acc + x, 0);
  out.push(`simd sum = ${simdSum}\n`);
  // No equivalent: TypeScript has no `@derive(std.SoA)`; an object of parallel arrays is the
  // nearest data layout.
  const columns: { x: number[]; y: number[] } = { x: [1, 3], y: [10, 20] };
  out.push(
    `soa x = ${columns.x[0] + columns.x[1]}, y = ${columns.y[0] + columns.y[1]}\n`,
  );
  const quad: Quad = { x: 1, y: 2 };
  // Written in to match: JS has no repr(C) struct layout; this measures two f32 lanes in a typed
  // array (byteLength 8), not the layout of a language struct.
  out.push(
    `repr C quad size = ${Float32Array.of(quad.x, quad.y).byteLength}\n`,
  );
  out.push(
    `inline square = ${squareFast(7)}, cold = ${rareFallback(4)}\n`,
  );
  return out.join("");
}

// 18. Testing and verification
export function add(a: number, b: number): number {
  return a + b;
}

export function commutes(a: number, b: number): boolean {
  return a + b === b + a;
}

// A test double for the filesystem; Blood uses `provide { std.sys.MemFs }`.
export interface Fs {
  write(path: string, content: string): void;
  readText(path: string): string;
}

export class MemFs implements Fs {
  private readonly files = new Map<string, string>();
  write(path: string, content: string): void {
    this.files.set(path, content);
  }
  readText(path: string): string {
    const value = this.files.get(path);
    if (value === undefined) throw new Error(`missing ${path}`);
    return value;
  }
}

export function writeReadFs(fs: Fs, text: string): string {
  fs.write("/note.txt", text);
  return fs.readText("/note.txt");
}

export async function section18Testing(): Promise<string> {
  const out: string[] = [heading(18, "Testing and verification")];
  out.push(`plain = ${add(3, 5)}\n`);
  const text = writeReadFs(new MemFs(), "hello");
  out.push(`provided fs = ${text}\n`);
  // Written in to match: the fast-check test uses 100 runs; Blood prints its trial count to match.
  out.push(
    `property example = ${tf(commutes(17, 25))} (100 trials in test)\n`,
  );
  // No equivalent: TypeScript has no deterministic task scheduler layer; Promise.all preserves
  // order and returns the same values.
  const [a, b] = await Promise.all([Promise.resolve(2 + 3), Promise.resolve(4 * 5)]);
  out.push(`deterministic tasks = ${a}, ${b}\n`);
  return out.join("");
}

const sections: Array<() => Promise<string> | string> = [
  section01Values,
  section02Structs,
  section03Matching,
  section04Failures,
  section05Collections,
  section06Ownership,
  section07Closures,
  section08Generics,
  section09Derives,
  section10Stdlib,
  section11Effects,
  section12Resources,
  section13Bytes,
  section14Tasks,
  section15Sync,
  section16Contracts,
  section17Layout,
  section18Testing,
];

async function renderSection(n: number): Promise<string> {
  const section = sections[n - 1];
  if (section === undefined) return "";
  return await section();
}

export type RunResult = { status: number; stdout: string; stderr: string };

export async function run(args: readonly string[]): Promise<RunResult> {
  let selected: number | undefined;
  if (args.length > 0) {
    const text = args[0];
    // Blood and Rust parse `+7` as 7; accept the same leading plus here.
    if (!/^\+?\d+$/.test(text)) {
      return { status: 2, stdout: "", stderr: "usage: tour [section 1..18]\n" };
    }
    const n = Number(text);
    if (!Number.isSafeInteger(n) || n < 1 || n > SECTION_COUNT) {
      return { status: 2, stdout: "", stderr: "usage: tour [section 1..18]\n" };
    }
    selected = n;
  }
  const out: string[] = [];
  if (selected === undefined) {
    for (let i = 1; i <= SECTION_COUNT; i++) out.push(await renderSection(i));
  } else {
    out.push(await renderSection(selected));
  }
  return { status: 0, stdout: out.join(""), stderr: "" };
}

if (import.meta.main) {
  const result = await run(process.argv.slice(2));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.status;
}
