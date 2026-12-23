use std::fmt;
use std::io::{self, Read, Write};
use std::num::IntErrorKind;
use std::process::ExitCode;

use serde::Serialize;

#[derive(Clone, Copy)]
enum Plan {
    Basic,
    Pro,
    Team,
}

struct PlanTerms {
    base: u64,
    seats: u64,
    extra: u64,
}

impl Plan {
    fn terms(self) -> PlanTerms {
        match self {
            Plan::Basic => PlanTerms {
                base: 1500,
                seats: 1,
                extra: 800,
            },
            Plan::Pro => PlanTerms {
                base: 3000,
                seats: 3,
                extra: 1000,
            },
            Plan::Team => PlanTerms {
                base: 5000,
                seats: 5,
                extra: 900,
            },
        }
    }
}

#[derive(Clone, Copy)]
enum Coupon {
    Save15,
    Credit500,
}

impl Coupon {
    fn discount_for(self, subtotal: u64) -> u64 {
        match self {
            Coupon::Save15 => subtotal * 15 / 100,
            Coupon::Credit500 => subtotal.min(500),
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct Invoice {
    subtotal: u64,
    discount: u64,
    tax: u64,
    total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputError {
    MalformedLine,
    ZeroSeats,
    TooManySeats,
    UnknownPlan,
    UnknownCoupon,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            InputError::MalformedLine => "malformed line",
            InputError::ZeroSeats => "zero seats",
            InputError::TooManySeats => "too many seats",
            InputError::UnknownPlan => "unknown plan",
            InputError::UnknownCoupon => "unknown coupon",
        })
    }
}

impl std::error::Error for InputError {}

#[derive(Debug)]
enum Failure {
    Line { line: usize, error: InputError },
    InvalidUtf8,
    Json(serde_json::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Line { line, error } => write!(f, "line {line}: {error}"),
            Failure::InvalidUtf8 => f.write_str("input is not valid UTF-8"),
            Failure::Json(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Failure::Line { error, .. } => Some(error),
            Failure::InvalidUtf8 => None,
            Failure::Json(error) => Some(error),
        }
    }
}

fn parse_plan(name: &str) -> Result<Plan, InputError> {
    match name {
        "basic" => Ok(Plan::Basic),
        "pro" => Ok(Plan::Pro),
        "team" => Ok(Plan::Team),
        _ => Err(InputError::UnknownPlan),
    }
}

fn parse_seats(text: &str) -> Result<u64, InputError> {
    let seats: u64 = match text.parse() {
        Ok(seats) => seats,
        Err(error) => {
            return Err(match error.kind() {
                IntErrorKind::PosOverflow => InputError::TooManySeats,
                _ => InputError::MalformedLine,
            });
        }
    };
    if seats > 1_000_000 {
        return Err(InputError::TooManySeats);
    }
    if seats == 0 {
        return Err(InputError::ZeroSeats);
    }
    Ok(seats)
}

fn parse_coupon(name: &str) -> Result<Coupon, InputError> {
    match name {
        "SAVE15" => Ok(Coupon::Save15),
        "CREDIT500" => Ok(Coupon::Credit500),
        _ => Err(InputError::UnknownCoupon),
    }
}

/// Rounds a non-negative fraction to the nearest integer, with exact halves going up.
fn round_half_up(numerator: u64, denominator: u64) -> u64 {
    (numerator * 2 + denominator) / (denominator * 2)
}

fn invoice_of(line: &str) -> Result<Invoice, InputError> {
    let parts: Vec<&str> = line.split_ascii_whitespace().collect();
    if parts.len() < 2 || parts.len() > 3 {
        return Err(InputError::MalformedLine);
    }
    let plan = parse_plan(parts[0])?;
    let seats = parse_seats(parts[1])?;
    let coupon = match parts.get(2) {
        Some(name) => Some(parse_coupon(name)?),
        None => None,
    };
    let terms = plan.terms();
    let extra = if seats > terms.seats {
        (seats - terms.seats) * terms.extra
    } else {
        0
    };
    let subtotal = terms.base + extra;
    let discount = coupon.map_or(0, |coupon| coupon.discount_for(subtotal));
    let taxable = subtotal - discount;
    let tax = round_half_up(taxable * 20, 100);
    Ok(Invoice {
        subtotal,
        discount,
        tax,
        total: taxable + tax,
    })
}

/// All invoice lines, or the first bad line; nothing is written unless every line succeeds.
fn run(text: &str) -> Result<String, Failure> {
    let mut out = String::new();
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        let invoice = invoice_of(line).map_err(|error| Failure::Line {
            line: line_no,
            error,
        })?;
        let json = serde_json::to_string(&invoice).map_err(Failure::Json)?;
        out.push_str(&json);
        out.push('\n');
    }
    Ok(out)
}

fn run_bytes(bytes: Vec<u8>) -> Result<String, Failure> {
    let input = String::from_utf8(bytes).map_err(|_| Failure::InvalidUtf8)?;
    run(&input)
}

fn main() -> ExitCode {
    let mut bytes = Vec::new();
    if io::stdin().read_to_end(&mut bytes).is_err() {
        return ExitCode::from(1);
    }
    let output = match run_bytes(bytes) {
        Ok(output) => output,
        Err(error) => {
            let _ = writeln!(io::stderr(), "error: {error}");
            return ExitCode::from(2);
        }
    };
    if io::stdout().write_all(output.as_bytes()).is_err() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
#[path = "bill_tests.rs"]
mod tests;
