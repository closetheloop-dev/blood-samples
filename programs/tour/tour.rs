use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{self, Write};
use std::num::IntErrorKind;
use std::path::{Component, Path};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

const SECTION_COUNT: u64 = 18;

fn heading(n: u64, name: &str) -> String {
    format!("== {n}. {name} ==\n")
}

fn tf(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn push_u64s(out: &mut String, xs: &[u64]) {
    let mut first = true;
    for x in xs {
        if !first {
            out.push_str(", ");
        }
        out.push_str(&x.to_string());
        first = false;
    }
}

fn push_strs(out: &mut String, xs: &[&str]) {
    let mut first = true;
    for x in xs {
        if !first {
            out.push_str(", ");
        }
        out.push_str(x);
        first = false;
    }
}

// 1. Values and strings
fn section_01_values() -> String {
    // Different: Rust locals are immutable unless declared `let mut`; Blood's `let` is mutable.
    let mut out = heading(1, "Values and strings");
    let sum: u64 = 7 + 5;
    // Rust integer division truncates toward zero, as Blood's does.
    let half: i64 = -7 / 2;
    let wide: u64 = u64::from(250u8);
    out.push_str(&format!(
        "arithmetic = {sum}, trunc = {half}, wide = {wide}\n"
    ));
    let name = "blood";
    let n: u64 = 12;
    let text = format!("hello {name} ({})", n + 1);
    out.push_str(&format!("text = {text}\n"));
    let built = format!("items: {n}, ok: {}", tf(true));
    out.push_str(&format!("built = {built}\n"));
    let raw = r"a\nb";
    let ch = 'A' as u64;
    out.push_str(&format!("raw = {raw}, char = {ch}\n"));
    // f64 is a distinct IEEE-754 double type, matching Blood's type rather than JS's one number.
    let ratio: f64 = 7.0 / 2.0;
    // Same as Blood: `[T; N]` is a fixed-size array with compile-time length N.
    let fixed: [u64; 3] = [5, 6, 7];
    out.push_str(&format!(
        "f64 = {ratio}, array = {}, array len = {}\n",
        fixed[1],
        fixed.len()
    ));
    out
}

// 2. Structs and enums
// Rust struct literals require every field; Blood field defaults become constructors here.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn shift(&mut self, dx: i64) {
        self.x += dx;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Dot,
    Rect { w: u64, h: u64 },
    Square(u64),
}

impl Shape {
    fn area(self) -> u64 {
        match self {
            Shape::Dot => 0,
            Shape::Rect { w, h } => w * h,
            Shape::Square(n) => n * n,
        }
    }
}

// Same as Blood: recursive enums hold children behind `Box<T>` so the value has finite size.
enum Expr {
    Lit(u64),
    Add(Box<Expr>, Box<Expr>),
}

fn eval(expr: Expr) -> u64 {
    match expr {
        Expr::Lit(n) => n,
        Expr::Add(a, b) => eval(*a) + eval(*b),
    }
}

fn section_02_structs() -> String {
    let mut out = heading(2, "Structs and enums");
    let x = 4;
    let mut p = Point { x, y: 2 };
    // Same as Blood: pattern destructuring binds fields; Point is Copy so p stays usable.
    let Point {
        x: point_x,
        y: point_y,
    } = p;
    p.shift(3);
    let updated = Point { x: 1, ..p };
    let Point { x: updated_x, .. } = updated;
    let defaulted = Point { x: 5, y: 0 };
    out.push_str(&format!(
        "point = ({}, {}), update = ({updated_x}, {}), default y = {}\n",
        p.x, p.y, updated.y, defaulted.y
    ));
    out.push_str(&format!("let pattern = ({point_x}, {point_y})\n"));
    out.push_str(&format!(
        "areas = dot:{}, rect:{}, square:{}\n",
        Shape::Dot.area(),
        Shape::Rect { w: 2, h: 3 }.area(),
        Shape::Square(3).area()
    ));
    let pair: (u64, &str) = (7, "tick");
    out.push_str(&format!("tuple = ({}, {})\n", pair.0, pair.1));
    let expr = Expr::Add(Box::new(Expr::Lit(2)), Box::new(Expr::Lit(3)));
    out.push_str(&format!("expr = {}\n", eval(expr)));
    out
}

// 3. Matching and Option
fn classify(n: u64) -> &'static str {
    match n {
        0 => "zero",
        x if x % 2 == 0 => "even",
        _ => "odd",
    }
}

fn doubled_some(value: Option<u64>) -> u64 {
    if let Some(v) = value { v * 2 } else { 0 }
}

fn unwrap_or_zero(value: Option<u64>) -> u64 {
    let Some(v) = value else { return 0 };
    v
}

fn is_vowel(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')
}

#[derive(Clone, Copy)]
enum Signal {
    Go,
    Wait,
    Stop,
}

fn go_or_wait(s: Signal) -> bool {
    // Same pattern-alternative idea as Blood's `is .Go | .Wait`, spelled with `matches!`.
    matches!(s, Signal::Go | Signal::Wait)
}

#[allow(clippy::manual_unwrap_or_default, clippy::manual_unwrap_or)]
fn section_03_matching() -> String {
    let mut out = heading(3, "Matching and Option");
    out.push_str(&format!(
        "classify = {}, {}, {}\n",
        classify(0),
        classify(8),
        classify(7)
    ));
    let some: Option<u64> = Some(5);
    let none: Option<u64> = None;
    let fallback = unwrap_or_zero(none);
    out.push_str(&format!(
        "option = {}, fallback = {fallback}\n",
        doubled_some(some)
    ));
    out.push_str(&format!(
        "let-else = {}, miss = {}\n",
        unwrap_or_zero(some),
        unwrap_or_zero(none)
    ));
    out.push_str(&format!(
        "vowel a = {}, z = {}\n",
        tf(is_vowel(b'a')),
        tf(is_vowel(b'z'))
    ));
    out.push_str(&format!(
        "or pattern = {}, {}\n",
        tf(go_or_wait(Signal::Go)),
        tf(go_or_wait(Signal::Stop))
    ));
    let _ = go_or_wait(Signal::Wait);
    let four = 4u64;
    let parity: &str = if four.is_multiple_of(2) {
        "even"
    } else {
        "odd"
    };
    // Same as Blood: Result is an ordinary enum with Ok/Err variants, matched explicitly.
    let ok_result: Result<u64, &str> = Ok(7);
    let err_result: Result<u64, &str> = Err("bad");
    let ok_value = match ok_result {
        Ok(value) => value,
        Err(_) => 0,
    };
    let err_len = match err_result {
        Ok(_) => 0,
        Err(msg) => msg.len(),
    };
    out.push_str(&format!(
        "if expr = {parity}, result = {ok_value}, err len = {err_len}\n"
    ));
    out
}

// 4. Typed failures
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MathError {
    DivideByZero,
    Limit { max: u64 },
}

impl MathError {
    fn message(self) -> String {
        match self {
            MathError::DivideByZero => "divide by zero".to_owned(),
            MathError::Limit { max } => format!("limit {max}"),
        }
    }
}

// Different: Rust has no `fails { E }` row; fallible functions return `Result<T, E>` and `?`
// propagates it. This is an ordinary return value, not an unchecked exception.
fn divide(n: u64, d: u64) -> Result<u64, MathError> {
    if d == 0 {
        return Err(MathError::DivideByZero);
    }
    if n > 100 {
        return Err(MathError::Limit { max: 100 });
    }
    Ok(n / d)
}

fn ratio(n: u64, d: u64) -> Result<String, MathError> {
    let q = divide(n, d)?;
    Ok(format!("ratio {q}"))
}

fn parse_u64(text: &str) -> Result<u64, &'static str> {
    match text.parse::<u64>() {
        Ok(value) => Ok(value),
        Err(error) => Err(match error.kind() {
            IntErrorKind::PosOverflow => "overflow",
            _ => "malformed",
        }),
    }
}

// Same as Blood's `?` on Option: `None` returns early from a function returning Option.
fn option_inc(o: Option<u64>) -> Option<u64> {
    let v = o?;
    Some(v + 1)
}

// Same as Blood's `?` on Result: `Err` returns early, preserving the error value.
fn result_inc(r: Result<u64, &'static str>) -> Result<u64, &'static str> {
    let v = r?;
    Ok(v + 1)
}

// Similar to Blood's `_ => ?`: handle malformed here and propagate the overflow error.
fn only_overflow(text: &str) -> Result<u64, &'static str> {
    match parse_u64(text) {
        Ok(value) => Ok(value),
        Err("malformed") => Ok(0),
        Err(other) => Err(other),
    }
}

// Same alternative-pattern idea as Blood's `Error.A | Error.B` catch arm, using Rust match arms.
fn catch_math_union() -> &'static str {
    match divide(10, 0) {
        Ok(_) => "ok",
        Err(MathError::DivideByZero | MathError::Limit { .. }) => "math",
    }
}

fn section_04_failures() -> String {
    let mut out = heading(4, "Typed failures");
    let ok = divide(10, 2).unwrap_or(0);
    let fallback = divide(10, 0).unwrap_or(0);
    out.push_str(&format!(
        "divide 10 / 2 = {ok}, default on zero = {fallback}\n"
    ));
    let msg = match divide(500, 2) {
        Ok(value) => format!("ok {value}"),
        Err(error) => error.message(),
    };
    let ratio_text = match ratio(10, 2) {
        Ok(text) => text,
        Err(error) => error.message(),
    };
    out.push_str(&format!("{ratio_text}, overflow = {msg}\n"));
    let parsed = parse_u64("42").unwrap_or(0);
    let bad = match parse_u64("nope") {
        Ok(_) => "ok",
        Err(reason) => reason,
    };
    out.push_str(&format!("parse 42 = {parsed}, bad = {bad}\n"));
    let union_caught = catch_math_union();
    let opt_inc = option_inc(Some(5)).unwrap_or(0);
    let opt_miss = option_inc(None).unwrap_or(0);
    let res_inc = result_inc(Ok(7)).unwrap_or(0);
    let res_err = match result_inc(Err("bad")) {
        Ok(_) => 0,
        Err(error) => error.len(),
    };
    let short_prop = only_overflow("nope").unwrap_or(0);
    let long_prop = only_overflow("999999999999999999999999999").unwrap_or(7);
    out.push_str(&format!(
        "catch union = {union_caught}, ? option = {opt_inc}, {opt_miss}, ? result = {res_inc}, {res_err}, _ => ? = {short_prop}, {long_prop}\n"
    ));
    out
}

// 5. Collections and loops
fn sum_to(n: u64) -> u64 {
    let mut i = 1u64;
    let mut acc = 0u64;
    loop {
        if i > n {
            return acc;
        }
        acc += i;
        i += 1;
    }
}

fn section_05_collections() -> String {
    let mut out = heading(5, "Collections and loops");
    let mut xs = vec![3u64, 1, 2];
    xs.push(4);
    xs.sort();
    let missing = xs.get(99).copied().unwrap_or(0);
    out.push_str("vec = ");
    push_u64s(&mut out, &xs);
    out.push_str(&format!(", missing = {missing}\n"));

    // Rust HashMap iteration order is randomized; BTreeMap keeps deterministic sorted order.
    let mut map = BTreeMap::new();
    map.insert("a", 1u64);
    map.insert("b", 2u64);
    out.push_str(&format!(
        "map a = {}, b = {}, keys = ",
        map.get("a").copied().unwrap_or(0),
        map.get("b").copied().unwrap_or(0)
    ));
    let keys: Vec<&str> = map.keys().copied().collect();
    push_strs(&mut out, &keys);
    out.push('\n');

    let mut set = BTreeSet::new();
    set.insert(2u64);
    set.insert(1u64);
    set.insert(2u64);
    out.push_str(&format!(
        "set len = {}, has 2 = {}, has 3 = {}\n",
        set.len(),
        tf(set.contains(&2)),
        tf(set.contains(&3))
    ));

    let mut total = 0u64;
    for i in 1..=5 {
        total += i;
    }
    out.push_str(&format!(
        "range sum = {total}, stateful sum = {}\n",
        sum_to(4)
    ));

    let xs2 = [1u64, 2, 3, 4, 5, 6];
    let evens: Vec<u64> = xs2.iter().copied().filter(|x| x % 2 == 0).collect();
    out.push_str("evens = ");
    push_u64s(&mut out, &evens);
    out.push('\n');
    // Different: Rust has no `for ... else`; this records the break result explicitly.
    let mut found = 0u64;
    for x in [4u64, 6, 8] {
        if x > 5 {
            found = x;
            break;
        }
    }
    let mut missed = 77u64;
    for x in 1u64..3 {
        if x == 9 {
            missed = x;
            break;
        }
    }
    // Same as Blood's `for x in mut xs`: `&mut` lets the loop edit elements in place.
    let mut edited = [1u64, 2, 3];
    for x in &mut edited {
        *x += 10;
    }
    // Same as Blood's `for x in move xs`: `into_iter()` consumes the array's elements.
    let consumed = [1u64, 2, 3];
    let moved_sum: u64 = consumed.into_iter().sum();
    out.push_str(&format!(
        "for else = {found}, {missed}, for mut = {}, {}, {}, for move = {moved_sum}\n",
        edited[0], edited[1], edited[2]
    ));
    out
}

// 6. Ownership and views
fn sum_vec(v: &[u64]) -> u64 {
    v.iter().sum()
}

fn take_len(v: Vec<u64>) -> usize {
    v.len()
}

fn bump(n: &mut u64) {
    *n += 1;
}

// Different: Rust needs an explicit lifetime for a borrowed field; Blood tracks view origins without one.
struct BorrowedText<'a> {
    text: &'a str,
}

fn section_06_ownership() -> String {
    let mut out = heading(6, "Ownership and views");
    let v = vec![1u64, 2, 3];
    let borrowed = sum_vec(&v);
    let still = v.len();
    let moved_len = take_len(vec![4, 5]);
    let mut n = 1u64;
    bump(&mut n);
    out.push_str(&format!(
        "borrowed sum = {borrowed}, still len = {still}, moved len = {moved_len}, bumped = {n}\n"
    ));

    let original = vec![1u64, 2, 3];
    let mut copy = original.clone();
    copy.push(4);
    out.push_str("cloned = ");
    push_u64s(&mut out, &copy);
    out.push_str(", original = ");
    push_u64s(&mut out, &original);
    out.push('\n');

    let text = "ring buffer";
    let tail = &text[5..];
    let parts: Vec<&str> = "a,b,c".split(',').collect();
    out.push_str(&format!(
        "tail = {tail}, owned = {tail}, parts = {} ({})\n",
        parts.len(),
        parts[1]
    ));

    // Same borrow idea as Blood's `view str` field, made explicit with a Rust lifetime.
    let source = "hello view";
    let holder = BorrowedText { text: &source[6..] };
    // Same as Blood's std.mem.swap: std::mem::swap exchanges two mutable places.
    let mut left = 1u64;
    let mut right = 2u64;
    std::mem::swap(&mut left, &mut right);
    // Same as Blood's slice `.to_vec()`: copy a borrowed slice into an owned Vec.
    let base = [5u64, 6, 7];
    let copied: Vec<u64> = base[1..].to_vec();
    out.push_str(&format!(
        "view field = {}, swap = {left}, {right}, to_vec = {}, {}\n",
        holder.text,
        copied.len(),
        copied[0]
    ));

    let mut slot: Option<u64> = Some(9);
    let taken = std::mem::take(&mut slot).unwrap_or(0);
    let old = slot.replace(4);
    out.push_str(&format!(
        "slot taken = {taken}, old none = {}, slot = {}\n",
        tf(old.is_none()),
        slot.unwrap_or(0)
    ));
    out
}

// 7. Closures
// Closures are first-class values in Rust, unlike Blood's second-class inline closures.
fn twice<T: Copy>(x: T, f: impl Fn(T) -> T) -> T {
    f(f(x))
}

fn run_zero(f: impl Fn() -> u64) -> u64 {
    f()
}

fn section_07_closures() -> String {
    let mut out = heading(7, "Closures");
    let nums = [1u64, 2, 3, 4];
    let squares: Vec<u64> = nums.iter().map(|x| x * x).collect();
    out.push_str("map = ");
    push_u64s(&mut out, &squares);
    out.push('\n');
    let total = nums.iter().fold(0u64, |acc, x| acc.wrapping_add(*x));
    let found = nums
        .iter()
        .position(|x| *x > 2)
        .map_or(99u64, |index| index as u64);
    out.push_str(&format!(
        "fold = {total}, find > 2 = {found}, any > 4 = {}, all > 0 = {}\n",
        tf(nums.iter().any(|x| *x > 4)),
        tf(nums.iter().all(|x| *x > 0))
    ));
    let mut ranked = nums.to_vec();
    ranked.sort_by(|a, b| b.cmp(a));
    out.push_str("sorted desc = ");
    push_u64s(&mut out, &ranked);
    out.push('\n');
    out.push_str(&format!(
        "twice = {}, zero-arg = {}\n",
        twice(3u64, |x| x + 2),
        run_zero(|| 42)
    ));
    out
}

// 8. Generics and traits
trait Measure {
    fn measure(&self) -> u64;
}

#[derive(Clone, Copy)]
struct BoxSize {
    side: u64,
}

impl Measure for BoxSize {
    fn measure(&self) -> u64 {
        self.side * self.side
    }
}

#[derive(Clone, Copy)]
struct LineSize {
    len: u64,
}

impl Measure for LineSize {
    fn measure(&self) -> u64 {
        self.len
    }
}

fn measure_twice<T: Measure + Copy>(value: T) -> u64 {
    value.measure() * 2
}

fn largest<T: Ord + Copy>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn identity<T>(x: T) -> T {
    x
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Pair<T> {
    left: T,
    right: T,
}

fn section_08_generics() -> String {
    let mut out = heading(8, "Generics and traits");
    out.push_str(&format!(
        "largest = {}, {}, identity = {}\n",
        largest(3u64, 9),
        largest(-2i64, -5),
        identity(5u64)
    ));
    let p = Pair {
        left: 1u64,
        right: 2u64,
    };
    out.push_str(&format!(
        "pair equal = {}\n",
        tf(p == Pair { left: 1, right: 2 })
    ));
    out.push_str(&format!(
        "measure box = {}, line = {}\n",
        measure_twice(BoxSize { side: 3 }),
        measure_twice(LineSize { len: 7 })
    ));
    out
}

// 9. Derives, JSON, and refined types
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RecordItem {
    id: u64,
    name: String,
}

// No equivalent: Rust has no refined `type ... where self <= 100`; a checked newtype is the
// nearest thing.
struct Percent(u64);

impl Percent {
    fn new(n: u64) -> Self {
        assert!(n <= 100, "percent must be <= 100");
        Self(n)
    }

    fn check(n: u64) -> Option<Self> {
        if n <= 100 { Some(Self(n)) } else { None }
    }

    fn value(self) -> u64 {
        self.0
    }
}

fn section_09_derives() -> String {
    let mut out = heading(9, "Derives, JSON, and refined types");
    let version = Version {
        major: 1,
        minor: 2,
        patch: 3,
    };
    let earlier = Version {
        major: 1,
        minor: 0,
        patch: 0,
    };
    let def = Version::default();
    let version_set = HashSet::from([version]);
    out.push_str(&format!(
        "version = {}.{}.{}, cmp = {}, default = {}.{}.{}, hash set = {}\n",
        version.major,
        version.minor,
        version.patch,
        if version > earlier {
            "greater"
        } else {
            "not greater"
        },
        def.major,
        def.minor,
        def.patch,
        tf(version_set.contains(&version))
    ));
    // No equivalent: Rust has no Show derive; Debug formatting is the nearest output.
    out.push_str(&format!("shown = {version:?}\n"));

    let rec = RecordItem {
        id: 7,
        name: "ada".to_owned(),
    };
    let encoded = serde_json::to_string(&rec).unwrap_or_else(|_| "bad".to_owned());
    let decoded: RecordItem = serde_json::from_str(&encoded).unwrap_or_else(|_| RecordItem {
        id: 0,
        name: "bad".to_owned(),
    });
    let bad_json = serde_json::from_str::<RecordItem>("{\"id\":").is_err();
    out.push_str(&format!("json = {encoded}\n"));
    out.push_str(&format!(
        "decoded = {}/{}, bad json = {}\n",
        decoded.id,
        decoded.name,
        tf(bad_json)
    ));

    let p = Percent::new(42);
    out.push_str(&format!(
        "percent = {}, 42 valid = {}, 101 valid = {}\n",
        p.value(),
        tf(Percent::check(42).is_some()),
        tf(Percent::check(101).is_some())
    ));
    out
}

// 10. Standard library
// No equivalent: std::path has no lexical normalize; fold components manually.
fn normalize_path(path: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in Path::new(path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    parts.join("/")
}

// No equivalent: Rust std has no RFC 3339 parser/formatter and this workspace adds no time crate;
// this same-day addition shows the result without pretending it is a full calendar library.
fn add_seconds_rfc3339(text: &str, add: u64) -> String {
    let (date, rest) = text.split_once('T').unwrap_or((text, ""));
    let time = rest.strip_suffix('Z').unwrap_or(rest);
    let mut fields = time.split(':');
    let h: u64 = fields.next().unwrap_or("0").parse().unwrap_or(0);
    let m: u64 = fields.next().unwrap_or("0").parse().unwrap_or(0);
    let s: u64 = fields.next().unwrap_or("0").parse().unwrap_or(0);
    let total = h * 3600 + m * 60 + s + add;
    format!(
        "{date}T{:02}:{:02}:{:02}Z",
        total / 3600,
        (total % 3600) / 60,
        total % 60
    )
}

fn section_10_stdlib() -> String {
    let mut out = heading(10, "Standard library");
    let joined = Path::new("site").join("pages/index.html");
    let parent = Path::new("site/pages/index.html")
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let normalized = normalize_path("site/./pages/../index.html");
    out.push_str(&format!(
        "path = {}, parent = {parent}, normalized = {normalized}\n",
        joined.display()
    ));
    let when = add_seconds_rfc3339("2026-12-22T09:30:00Z", 90);
    out.push_str(&format!("time = {when}\n"));
    // No equivalent: Rust std has no arbitrary-precision integer and the workspace has no bigint
    // crate; u128 is the widest primitive and covers this value exactly.
    let big: u128 = 18_446_744_073_709_551_616u128 + 1;
    out.push_str(&format!("big = {big}\n"));
    // No equivalent: Blood's JSON cursor scans without a DOM; serde_json::Value builds a tree.
    let doc: serde_json::Value =
        serde_json::from_str("{\"id\":7,\"name\":\"ada\",\"tags\":[\"a\",\"b\"]}")
            .unwrap_or(serde_json::Value::Null);
    let id = doc
        .get("id")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    let name = doc
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("missing");
    let tag = doc
        .get("tags")
        .and_then(serde_json::Value::as_array)
        .and_then(|tags| tags.first())
        .and_then(serde_json::Value::as_str)
        .unwrap_or("missing");
    out.push_str(&format!("json cursor = id {id}, name {name}, tag {tag}\n"));
    let text = "héllo";
    out.push_str(&format!(
        "unicode bytes = {}, chars = {}\n",
        text.len(),
        text.chars().count()
    ));
    out
}

// 11. Effects: needs, provide, and layers
// No equivalent: Rust has no `needs`/`provide` layer system; traits and generic parameters pass
// capabilities explicitly instead.
trait Greeter {
    fn greet(&self, name: &str) -> String;
}

struct PlainGreeter;

impl Greeter for PlainGreeter {
    fn greet(&self, name: &str) -> String {
        format!("hi {name}")
    }
}

struct LoudGreeter;

impl Greeter for LoudGreeter {
    fn greet(&self, name: &str) -> String {
        format!("HI {name}")
    }
}

struct BannerGreeter<G: Greeter> {
    inner: G,
}

impl<G: Greeter> Greeter for BannerGreeter<G> {
    fn greet(&self, name: &str) -> String {
        format!("** {} **", self.inner.greet(name))
    }
}

fn greet_name(greeter: &impl Greeter, name: &str) -> String {
    greeter.greet(name)
}

// Written in to match: Blood's Clock.Fixed starts at 0; this standalone struct supplies that value.
struct FixedClock;

impl FixedClock {
    fn now(&self) -> u64 {
        0
    }
}

type LayerLog = Arc<Mutex<Vec<String>>>;

fn layer_log_push(log: &LayerLog, entry: String) {
    log.lock()
        .unwrap_or_else(|error| error.into_inner())
        .push(entry);
}

// No equivalent: Rust has no layer declarations or layer state; this RAII adapter records setup
// in its constructor and teardown in Drop (reverse construction order = LIFO, like Blood's defer).
struct TaggedGreeter<G: Greeter> {
    inner: G,
    prefix: String,
    tag: String,
    log: LayerLog,
}

impl<G: Greeter> TaggedGreeter<G> {
    fn new(tag: &str, log: LayerLog, inner: G) -> Self {
        layer_log_push(&log, format!("setup:{tag}"));
        Self {
            inner,
            prefix: format!("[{tag}]"),
            tag: tag.to_owned(),
            log,
        }
    }
}

impl<G: Greeter> Greeter for TaggedGreeter<G> {
    fn greet(&self, name: &str) -> String {
        format!("{} {}", self.prefix, self.inner.greet(name))
    }
}

impl<G: Greeter> Drop for TaggedGreeter<G> {
    fn drop(&mut self) {
        layer_log_push(&self.log, format!("down:{}", self.tag));
    }
}

// No equivalent: a failing layer initializer becomes a fallible constructor returning Result.
struct CheckedGreeter {
    label: String,
}

impl CheckedGreeter {
    fn new(tag: &str) -> Result<Self, &'static str> {
        if tag.is_empty() {
            Err("malformed")
        } else {
            Ok(Self {
                label: tag.to_owned(),
            })
        }
    }
}

impl Greeter for CheckedGreeter {
    fn greet(&self, name: &str) -> String {
        format!("checked:{} {name}", self.label)
    }
}

fn section_11_effects() -> String {
    let mut out = heading(11, "Effects and layers");
    let plain = PlainGreeter;
    let loud = LoudGreeter;
    let banner = BannerGreeter {
        inner: PlainGreeter,
    };
    let quiet = (PlainGreeter, FixedClock);
    out.push_str(&format!("plain = {}\n", greet_name(&plain, "blood")));
    out.push_str(&format!("loud = {}\n", greet_name(&loud, "blood")));
    out.push_str(&format!("banner = {}\n", greet_name(&banner, "blood")));
    out.push_str(&format!(
        "bundle = {} @ {}\n",
        greet_name(&quiet.0, "clock"),
        quiet.1.now()
    ));
    let log: LayerLog = Arc::new(Mutex::new(Vec::new()));
    let stacked = {
        let one = TaggedGreeter::new("one", Arc::clone(&log), PlainGreeter);
        let two = TaggedGreeter::new("two", Arc::clone(&log), one);
        greet_name(&two, "blood")
    };
    let log_text = log
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .join(",");
    out.push_str(&format!("layers = {stacked}\n"));
    out.push_str(&format!("layer log = {log_text}\n"));
    let layer_fail = match CheckedGreeter::new("") {
        Ok(greeter) => greet_name(&greeter, "blood"),
        Err(_) => "failed".to_owned(),
    };
    let layer_ok = match CheckedGreeter::new("yes") {
        Ok(greeter) => greet_name(&greeter, "blood"),
        Err(_) => "unexpected".to_owned(),
    };
    out.push_str(&format!(
        "layer fail = {layer_fail}, checked = {layer_ok}\n"
    ));
    out
}

// 12. Resources, defer, and linear types
// Rust runs Drop in reverse declaration order; this guard is the nearest thing to Blood's `defer`.
struct DeferLog<'a> {
    log: &'a mut String,
    tags: Vec<&'static str>,
}

impl Drop for DeferLog<'_> {
    fn drop(&mut self) {
        while let Some(tag) = self.tags.pop() {
            self.log.push_str(tag);
        }
    }
}

// Different: Rust has no `defer`/`errdefer` keywords; a Drop guard models deferred cleanup.
fn defer_order() -> String {
    let mut log = String::new();
    {
        let mut defers = DeferLog {
            log: &mut log,
            tags: Vec::new(),
        };
        defers.tags.push("a");
        defers.tags.push("b");
        defers.log.push_str("body:");
    }
    log
}

// A Drop guard runs its cleanup even when the function returns early, like Blood's `defer`.
fn early_return(log: &mut String) -> u64 {
    let defers = DeferLog {
        log,
        tags: vec!["d"],
    };
    defers.log.push('e');
    if !defers.log.is_empty() {
        return 7;
    }
    0
}

fn failing_work() -> Result<(), &'static str> {
    Err("fail")
}

// Different: no errdefer keyword; explicit error-branch cleanup runs only on failure.
fn cleanup_run(fail_it: bool) -> String {
    let mut log = String::new();
    let mut defers: Vec<&'static str> = Vec::new();
    let mut errdefers: Vec<&'static str> = Vec::new();
    defers.push("d");
    errdefers.push("e");
    log.push_str("f:");
    if fail_it && failing_work().is_err() {
        while let Some(tag) = errdefers.pop() {
            log.push_str(tag);
        }
    }
    while let Some(tag) = defers.pop() {
        log.push_str(tag);
    }
    log
}

// Different: Rust has no `linear` keyword; moving a non-Copy value into a function transfers
// ownership, but a dropped value is not a compile error like Blood's linear_not_consumed.
struct Token {
    id: u64,
}

fn consume_token(token: Token) -> u64 {
    token.id
}

fn arena_sum() -> u64 {
    // No equivalent: Rust std has no arena-provided slice regions; a plain stack array is used here.
    let xs = [7u64; 4];
    xs.iter().sum()
}

fn section_12_resources() -> String {
    let mut out = heading(12, "Resources, defer, and linear types");
    out.push_str(&format!("defer = {}\n", defer_order()));
    out.push_str(&format!(
        "cleanup ok = {}, fail = {}\n",
        cleanup_run(false),
        cleanup_run(true)
    ));
    let mut early_log = String::new();
    let early_value = early_return(&mut early_log);
    out.push_str(&format!(
        "early return = {early_value}, log = {early_log}\n"
    ));
    let token = Token { id: 42 };
    out.push_str(&format!("linear token = {}\n", consume_token(token)));
    // Different: Rust Vec/Option are not linear containers; values are moved and dropped normally.
    let bag = vec![Token { id: 1 }, Token { id: 2 }];
    let bag_sum: u64 = bag.into_iter().map(consume_token).sum();
    let opt_token = Some(Token { id: 9 });
    let opt_value = match opt_token {
        Some(tk) => consume_token(tk),
        None => 0,
    };
    out.push_str(&format!("linear vec = {bag_sum}, option = {opt_value}\n"));
    out.push_str(&format!("arena sum = {}\n", arena_sum()));
    out
}

// 13. Bytes and encoding
// No equivalent: Rust std has no growable `Bytes` buffer, `Writer` with checked endian writes,
// or `bind.Pack` derive; `Vec<u8>`, slices, and manual big-endian bytes model the same output.
#[derive(Clone, PartialEq, Eq)]
struct Tag {
    id: u32,
    name: String,
}

fn pack_tag(tag: &Tag) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&tag.id.to_be_bytes());
    out.extend_from_slice(&(tag.name.len() as u32).to_be_bytes());
    out.extend_from_slice(tag.name.as_bytes());
    out
}

fn unpack_tag(bytes: &[u8]) -> Option<Tag> {
    let id = u32::from_be_bytes(bytes.get(0..4)?.try_into().ok()?);
    let len = u32::from_be_bytes(bytes.get(4..8)?.try_into().ok()?) as usize;
    let name = std::str::from_utf8(bytes.get(8..8 + len)?).ok()?.to_owned();
    Some(Tag { id, name })
}

fn varint_len(mut x: u64) -> u64 {
    let mut n = 1;
    while x >= 128 {
        x /= 128;
        n += 1;
    }
    n
}

fn zigzag(x: i64) -> u64 {
    if x >= 0 {
        (x as u64) * 2
    } else {
        ((-(x + 1)) as u64) * 2 + 1
    }
}

fn section_13_bytes() -> String {
    let mut out = heading(13, "Bytes and encoding");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"hello");
    bytes.push(b',');
    bytes.extend_from_slice(b"blood");
    let text = String::from_utf8(bytes.clone()).unwrap_or_else(|_| "malformed".to_owned());
    out.push_str(&format!("bytes text = {text}, len = {}\n", bytes.len()));

    let mut frame = [0u8; 6];
    frame[4..].copy_from_slice(b"hi");
    let payload_len = (frame.len() - 4) as u32;
    frame[0..4].copy_from_slice(&payload_len.to_be_bytes());
    let header = u32::from_be_bytes(frame[0..4].try_into().unwrap_or([0; 4]));
    out.push_str(&format!("frame len = {}, header = {header}\n", frame.len()));

    let bad = vec![0xffu8];
    let good = b"ok";
    let valid_good = std::str::from_utf8(good).is_ok();
    let invalid = std::str::from_utf8(&bad).is_err();
    let rejected = String::from_utf8(bad.clone()).is_err();
    let decode_bad = if String::from_utf8(bad.clone()).is_ok() {
        "ok"
    } else {
        "malformed"
    };
    let lossy = String::from_utf8_lossy(&bad);
    out.push_str(&format!(
        "utf8 valid = {}, invalid = {}, validate = {}, decode = {decode_bad}, lossy len = {}\n",
        tf(valid_good),
        tf(invalid),
        tf(rejected),
        lossy.len()
    ));

    let mut writer = Vec::new();
    writer.extend_from_slice(&0x1234u16.to_be_bytes());
    writer.push(7);
    let high = u16::from_be_bytes([writer[0], writer[1]]);
    let low = writer[2];
    out.push_str(&format!("writer = {high}, {low}\n"));

    let tag = Tag {
        id: 7,
        name: "ok".to_owned(),
    };
    let packed = pack_tag(&tag);
    let decoded = unpack_tag(&packed);
    let roundtrip = decoded.as_ref() == Some(&tag);
    let magic = b"BLD2"[0];
    out.push_str(&format!(
        "pack roundtrip = {}, varint(300) = {}, zigzag(-1) = {}, magic = {magic}\n",
        tf(roundtrip),
        varint_len(300),
        zigzag(-1)
    ));
    out
}

// 14. Scoped concurrency and cancellation
async fn fail_divide() -> Result<u64, MathError> {
    Err(MathError::DivideByZero)
}

// No equivalent: Rust has no lexical task scopes or `race`/`race_ok` blocks. Tokio's `select!`
// races futures: the losing future is dropped where it is suspended. In `race_ok`, a
// failed arm does not cancel its sibling, so its future stays pinned until a success arrives.
async fn race_ok_demo() -> u64 {
    let mut failed = Box::pin(fail_divide());
    let mut good = Box::pin(async { Ok::<u64, MathError>(41u64) });
    let mut failed_done = false;
    let mut good_done = false;
    loop {
        tokio::select! {
            biased;
            result = &mut failed, if !failed_done => {
                failed_done = true;
                if let Ok(value) = result { break value; }
            }
            result = &mut good, if !good_done => {
                good_done = true;
                if let Ok(value) = result { break value; }
            }
            else => break 0,
        }
    }
}

// No equivalent: Tokio tasks are aborted through their JoinHandle; abort drops the future before
// its sleep completes, so the flag stays zero like Blood's canceled sleeping task.
async fn cancel_probe() -> bool {
    let ran = Arc::new(AtomicU64::new(0));
    let ran_task = Arc::clone(&ran);
    let handle = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        ran_task.store(1, Ordering::Release);
    });
    handle.abort();
    let _ = handle.await;
    ran.load(Ordering::Acquire) == 0
}

async fn section_14_tasks() -> String {
    let mut out = heading(14, "Scoped concurrency and cancellation");
    let (a, b) = tokio::join!(async { 2u64 + 3u64 }, async { 4u64 * 5u64 });
    out.push_str(&format!("all = {a}, {b}\n"));
    let forked = tokio::spawn(async { 7u64 * 6u64 }).await.unwrap_or(0);
    out.push_str(&format!("scoped fork = {forked}\n"));
    // No equivalent: Tokio has no `scope(max_concurrency = N)`; these three futures are joined
    // directly and the cap is not enforced in this translation.
    let capped = {
        let (a, b, c) = tokio::join!(async { 1u64 }, async { 2u64 }, async { 3u64 });
        a + b + c
    };
    out.push_str(&format!("scope cap = {capped}\n"));
    let got = race_ok_demo().await;
    // `tokio::select!` returns when the right arm is ready first; the left arm's future (which
    // yielded) is dropped and canceled at that await point.
    let raced = tokio::select! {
        biased;
        value = async { tokio::task::yield_now().await; 9u64 } => value,
        value = async { 9u64 } => value,
    };
    out.push_str(&format!("race_ok = {got}, race = {raced}\n"));
    // Different: tokio_util's CancellationToken is the nearest cancel flag; it is not linear.
    let scope_token = CancellationToken::new();
    scope_token.cancel();
    let cancelled = scope_token.is_cancelled();
    let source = CancellationToken::new();
    let token = source.clone();
    source.cancel();
    let source_cancelled = token.is_cancelled();
    out.push_str(&format!(
        "cancelled = {}, cancel source = {}\n",
        tf(cancelled),
        tf(source_cancelled)
    ));
    // Same Result shape as Blood's Task.join; tokio also adds JoinError for a canceled task.
    let join_err = {
        let task = tokio::spawn(async { fail_divide().await });
        match task.await {
            Ok(Ok(value)) => value,
            Ok(Err(_)) | Err(_) => 77u64,
        }
    };
    out.push_str(&format!("task join err = {join_err}\n"));
    out.push_str(&format!(
        "task cancel = {}\n",
        if cancel_probe().await { "ok" } else { "bad" }
    ));
    // No equivalent: `all` canceling siblings on failure is modeled with select!: the failing
    // arm wins and the sibling's 1 s sleep is dropped before it can run.
    let sibling_ran = Arc::new(AtomicU64::new(0));
    let sibling_ran_task = Arc::clone(&sibling_ran);
    let mut fail_arm = Box::pin(fail_divide());
    let mut sibling = Box::pin(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        sibling_ran_task.store(1, Ordering::Release);
        7u64
    });
    let all_failed = tokio::select! {
        biased;
        result = &mut fail_arm => result.is_err(),
        _ = &mut sibling => false,
    };
    drop(sibling);
    let sibling_value = sibling_ran.load(Ordering::Acquire);
    out.push_str(&format!(
        "all failed = {}, sibling ran = {}\n",
        tf(all_failed),
        tf(sibling_value != 0)
    ));
    // Real timeout: tokio::time::timeout drops the sleeping body when 10 ms elapse and reports
    // the elapsed deadline as an error.
    let timed_out = tokio::time::timeout(Duration::from_millis(10), async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        5u64
    })
    .await
    .is_err();
    // Same as Blood's fast path: a quick body finishes before the 5 s deadline.
    let fast_timeout = tokio::time::timeout(Duration::from_secs(5), async { 5u64 })
        .await
        .unwrap_or(0);
    out.push_str(&format!(
        "timeout = {}, fast = {fast_timeout}\n",
        tf(timed_out)
    ));
    out
}

// 15. Sync primitives and parallel work
struct ChannelSink {
    tx: std::sync::mpsc::Sender<u64>,
    closed: Arc<AtomicBool>,
}

impl ChannelSink {
    fn try_send(&self, item: u64) -> bool {
        if self.closed.load(Ordering::Acquire) {
            false
        } else {
            self.tx.send(item).is_ok()
        }
    }
}

fn section_15_sync() -> String {
    let mut out = heading(15, "Sync primitives and parallel work");
    let counter = AtomicU64::new(0);
    counter.fetch_add(1, Ordering::Relaxed);
    out.push_str(&format!("atomic = {}\n", counter.load(Ordering::Acquire)));
    // Same as Blood's compare_exchange: Rust returns Result<old, old> and reports success via Ok.
    let cas = AtomicU64::new(1);
    let cas1 = cas.compare_exchange(1, 2, Ordering::AcqRel, Ordering::Acquire);
    let cas2 = cas.compare_exchange(1, 3, Ordering::AcqRel, Ordering::Acquire);
    let old1 = match cas1 {
        Ok(v) | Err(v) => v,
    };
    let old2 = match cas2 {
        Ok(v) | Err(v) => v,
    };
    out.push_str(&format!(
        "compare_exchange = {old1}, {}, {old2}, {}, now = {}\n",
        tf(cas1.is_ok()),
        tf(cas2.is_ok()),
        cas.load(Ordering::Acquire)
    ));
    let m = Mutex::new(10u64);
    {
        let mut value = m.lock().unwrap_or_else(|error| error.into_inner());
        *value += 5;
    }
    let m_value = Mutex::into_inner(m).unwrap_or(0);
    out.push_str(&format!("mutex = {m_value}\n"));
    // No equivalent: Rust std has Arc, a non-linear reference-counted pointer, not Blood's linear Shared.
    let shared = Arc::new(10u64);
    let shared_value = *shared * 2;
    out.push_str(&format!("shared = {shared_value}\n"));
    // No equivalent: Rust has Arc<Mutex<T>>, not Blood's linear Shared<Mutex<T>>; two scoped threads
    // contend on the std mutex in place of two `fork`s calling `Shared.share`/`with_mutex`.
    let shared_mu = Arc::new(Mutex::new(10u64));
    let (inc_a, inc_b) = std::thread::scope(|scope| {
        let first = {
            let shared_ref = Arc::clone(&shared_mu);
            scope.spawn(move || {
                let mut value = shared_ref.lock().unwrap_or_else(|e| e.into_inner());
                *value += 1;
                *value
            })
        };
        let second = {
            let shared_ref = Arc::clone(&shared_mu);
            scope.spawn(move || {
                let mut value = shared_ref.lock().unwrap_or_else(|e| e.into_inner());
                *value += 1;
                *value
            })
        };
        (first.join().unwrap_or(0), second.join().unwrap_or(0))
    });
    let shared_final = *shared_mu.lock().unwrap_or_else(|e| e.into_inner());
    out.push_str(&format!(
        "shared mutex = {shared_final}, join sum = {}\n",
        inc_a + inc_b
    ));
    // No equivalent: std::sync::mpsc is MPSC, not Blood's linear MPMC Channel; a cloned Sender
    // models a Sink and an AtomicBool models Channel.close while buffered items stay drainable.
    let (tx, rx) = std::sync::mpsc::channel::<u64>();
    let closed = Arc::new(AtomicBool::new(false));
    let sink = ChannelSink {
        tx: tx.clone(),
        closed: Arc::clone(&closed),
    };
    let accepted = sink.try_send(7);
    let accepted2 = sink.try_send(8);
    closed.store(true, Ordering::Release);
    let first = rx.recv().unwrap_or(0);
    let second = rx.recv().unwrap_or(0);
    let closed_empty = rx.try_recv().is_err() && closed.load(Ordering::Acquire);
    let late_rejected = !sink.try_send(9);
    drop(sink);
    drop(tx);
    let leftover: Vec<u64> = rx.try_iter().collect();
    out.push_str(&format!(
        "channel = {first}, {second}, accepted = {}, closed = {}, late rejected = {}, left = {}\n",
        tf(accepted && accepted2),
        tf(closed_empty),
        tf(late_rejected),
        leftover.len()
    ));
    // No equivalent: std has no WaitFlag; an AtomicBool carries the flag state.
    let flag = AtomicBool::new(false);
    flag.store(true, Ordering::Release);
    out.push_str(&format!(
        "wait flag = {}\n",
        tf(flag.load(Ordering::Acquire))
    ));
    let inputs = [1u64, 2, 3, 4];
    let squares: Vec<u64> = std::thread::scope(|scope| {
        let handles: Vec<_> = inputs.iter().map(|&x| scope.spawn(move || x * x)).collect();
        handles.into_iter().map(|h| h.join().unwrap_or(0)).collect()
    });
    out.push_str("par_map = ");
    push_u64s(&mut out, &squares);
    out.push('\n');
    out
}

// 16. Contracts, budgets, and overflow
// No equivalent: Rust has runtime asserts, not requires/ensures clauses or @budget attributes.
fn midpoint(a: u64, b: u64) -> u64 {
    assert!(a <= b, "requires a <= b");
    let r = a + (b - a) / 2;
    assert!(r >= a && r <= b, "ensures midpoint is between a and b");
    r
}

// Rust debug builds check arithmetic and release builds wrap; Blood checks arithmetic in every
// build and `@overflow(wrap)` opts this one function out.
fn wrap_add(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

fn budgeted(n: u64) -> u64 {
    n * 2 + 1
}

fn section_16_contracts() -> String {
    let mut out = heading(16, "Contracts, budgets, and overflow");
    out.push_str(&format!("midpoint = {}\n", midpoint(10, 20)));
    out.push_str(&format!("overflow wrap = {}\n", wrap_add(250, 10)));
    out.push_str(&format!("budget = {}\n", budgeted(21)));
    out
}

// 17. Layout, SIMD, and performance
#[repr(C)]
#[allow(dead_code)]
struct Quad {
    x: f32,
    y: f32,
}

#[repr(align(16))]
#[allow(dead_code)]
struct Aligned {
    a: u64,
    b: u64,
}

// No equivalent: Rust has no `@derive(std.SoA)`; parallel columns are written by hand.
struct Columns {
    x: Vec<u64>,
    y: Vec<u64>,
}

#[inline]
fn square_fast(x: u64) -> u64 {
    x * x
}

#[cold]
fn rare_fallback(x: u64) -> u64 {
    x + 1
}

fn section_17_layout() -> String {
    let mut out = heading(17, "Layout, SIMD, and performance");
    out.push_str(&format!(
        "size/align = {}/{}, aligned = {}\n",
        std::mem::size_of::<u64>(),
        std::mem::align_of::<u64>(),
        std::mem::align_of::<Aligned>()
    ));
    // No equivalent: stable Rust std has no portable SIMD type; the loop performs the same sum.
    let bytes = [3u8; 16];
    let simd_sum: u64 = bytes.iter().map(|&b| u64::from(b)).sum();
    out.push_str(&format!("simd sum = {simd_sum}\n"));
    let columns = Columns {
        x: vec![1u64, 3],
        y: vec![10u64, 20],
    };
    out.push_str(&format!(
        "soa x = {}, y = {}\n",
        columns.x[0] + columns.x[1],
        columns.y[0] + columns.y[1]
    ));
    out.push_str(&format!(
        "repr C quad size = {}\n",
        std::mem::size_of::<Quad>()
    ));
    out.push_str(&format!(
        "inline square = {}, cold = {}\n",
        square_fast(7),
        rare_fallback(4)
    ));
    out
}

// 18. Testing and verification
fn add(a: u64, b: u64) -> u64 {
    a + b
}

fn commutes(a: u64, b: u64) -> bool {
    a.wrapping_add(b) == b.wrapping_add(a)
}

// A test double for the filesystem; Blood uses `provide { std.sys.MemFs }`.
trait Fs {
    fn write(&mut self, path: &str, content: &str);
    fn read_text(&self, path: &str) -> Option<String>;
}

#[derive(Default)]
struct MemFs {
    files: HashMap<String, String>,
}

impl Fs for MemFs {
    fn write(&mut self, path: &str, content: &str) {
        self.files.insert(path.to_owned(), content.to_owned());
    }

    fn read_text(&self, path: &str) -> Option<String> {
        self.files.get(path).cloned()
    }
}

fn write_read_fs(fs: &mut impl Fs, text: &str) -> String {
    fs.write("/note.txt", text);
    fs.read_text("/note.txt")
        .unwrap_or_else(|| "missing".to_owned())
}

async fn section_18_testing() -> String {
    let mut out = heading(18, "Testing and verification");
    out.push_str(&format!("plain = {}\n", add(3, 5)));
    let mut fs = MemFs::default();
    let text = write_read_fs(&mut fs, "hello");
    out.push_str(&format!("provided fs = {text}\n"));
    // Written in to match: proptest runs 100 cases; Blood prints the same trial count.
    out.push_str(&format!(
        "property example = {} (100 trials in test)\n",
        tf(commutes(17, 25))
    ));
    let (a, b) = tokio::join!(async { 2u64 + 3u64 }, async { 4u64 * 5u64 });
    out.push_str(&format!("deterministic tasks = {a}, {b}\n"));
    out
}

async fn render_section(n: u64) -> String {
    match n {
        1 => section_01_values(),
        2 => section_02_structs(),
        3 => section_03_matching(),
        4 => section_04_failures(),
        5 => section_05_collections(),
        6 => section_06_ownership(),
        7 => section_07_closures(),
        8 => section_08_generics(),
        9 => section_09_derives(),
        10 => section_10_stdlib(),
        11 => section_11_effects(),
        12 => section_12_resources(),
        13 => section_13_bytes(),
        14 => section_14_tasks().await,
        15 => section_15_sync(),
        16 => section_16_contracts(),
        17 => section_17_layout(),
        18 => section_18_testing().await,
        _ => String::new(),
    }
}

async fn render(args: &[String]) -> Result<String, u8> {
    let selected = match args.first() {
        Some(text) => match text.parse::<u64>() {
            Ok(n) if (1..=SECTION_COUNT).contains(&n) => Some(n),
            _ => return Err(2),
        },
        None => None,
    };
    let mut out = String::new();
    match selected {
        None => {
            for n in 1..=SECTION_COUNT {
                out.push_str(&render_section(n).await);
            }
        }
        Some(n) => out.push_str(&render_section(n).await),
    }
    Ok(out)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let output = match render(&args).await {
        Ok(output) => output,
        Err(status) => {
            if status == 2 {
                let _ = writeln!(io::stderr(), "usage: tour [section 1..18]");
            }
            return ExitCode::from(status);
        }
    };
    if io::stdout().write_all(output.as_bytes()).is_err() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
#[path = "tour_tests.rs"]
mod tests;
