use std::fmt;
use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio_util::sync::CancellationToken;

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Hang,
    Ok { value: u64 },
    Fail { value: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Ok { value: u64 },
    Fail { value: u64 },
}

#[derive(Debug, PartialEq, Eq)]
struct HedgeResult {
    outcome: Outcome,
    cancelled: u64,
}

enum ArmResult {
    Ok(u64),
    Fail(u64),
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputError {
    Malformed { line: usize },
    TwoOk { line: usize },
    HangWithoutOk { line: usize },
    InvalidUtf8,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::Malformed { line } => write!(f, "line {line}: malformed line"),
            InputError::TwoOk { line } => write!(f, "line {line}: two ok arms"),
            InputError::HangWithoutOk { line } => write!(f, "line {line}: hang without ok"),
            InputError::InvalidUtf8 => f.write_str("input is not valid UTF-8"),
        }
    }
}

impl std::error::Error for InputError {}

fn parse_value(text: &str, line: usize) -> Result<u64, InputError> {
    let value: u64 = text.parse().map_err(|_| InputError::Malformed { line })?;
    // JS numbers are exact only to 2^53-1; refuse larger values identically on every side.
    if value > MAX_SAFE_INTEGER {
        return Err(InputError::Malformed { line });
    }
    Ok(value)
}

fn parse_arm(text: &str, line: usize) -> Result<Arm, InputError> {
    let parts: Vec<&str> = text.split_ascii_whitespace().collect();
    if parts.len() == 1 && parts[0] == "hang" {
        return Ok(Arm::Hang);
    }
    if parts.len() == 2 && (parts[0] == "ok" || parts[0] == "fail") {
        let value = parse_value(parts[1], line)?;
        return Ok(if parts[0] == "ok" {
            Arm::Ok { value }
        } else {
            Arm::Fail { value }
        });
    }
    Err(InputError::Malformed { line })
}

fn parse_line(line: &str, line_no: usize) -> Result<(Arm, Arm), InputError> {
    let mut parts = line.split('|');
    let (Some(left), Some(right), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(InputError::Malformed { line: line_no });
    };
    let left = parse_arm(left.trim_ascii(), line_no)?;
    let right = parse_arm(right.trim_ascii(), line_no)?;
    let left_ok = matches!(left, Arm::Ok { .. });
    let right_ok = matches!(right, Arm::Ok { .. });
    if left_ok && right_ok {
        return Err(InputError::TwoOk { line: line_no });
    }
    let left_hang = matches!(left, Arm::Hang);
    let right_hang = matches!(right, Arm::Hang);
    if (left_hang || right_hang) && !left_ok && !right_ok {
        return Err(InputError::HangWithoutOk { line: line_no });
    }
    Ok((left, right))
}

async fn run_arm(
    arm: Arm,
    own: &CancellationToken,
    sibling: &CancellationToken,
    cancelled: &AtomicU64,
) -> ArmResult {
    match arm {
        Arm::Ok { value } => {
            sibling.cancel();
            ArmResult::Ok(value)
        }
        Arm::Fail { value } => ArmResult::Fail(value),
        Arm::Hang => {
            own.cancelled().await;
            cancelled.fetch_add(1, Ordering::AcqRel);
            ArmResult::Cancelled
        }
    }
}

/// Both arms run as futures on one thread, while Blood's run on a thread pool. Cancellation is
/// cooperative here: an ok arm cancels its sibling's token, and `join!` waits for that sibling to
/// observe cancellation, count itself, and return. Nothing is merely dropped: dropping a Rust
/// future stops polling it at its next await and runs no async cleanup, so it does not by itself
/// guarantee that a task has stopped.
async fn hedge(left: Arm, right: Arm) -> HedgeResult {
    let cancelled = AtomicU64::new(0);
    let tokens = [CancellationToken::new(), CancellationToken::new()];
    let (left_result, right_result) = tokio::join!(
        run_arm(left, &tokens[0], &tokens[1], &cancelled),
        run_arm(right, &tokens[1], &tokens[0], &cancelled),
    );
    let outcome = match (left_result, right_result) {
        (ArmResult::Ok(value), _) | (_, ArmResult::Ok(value)) => Outcome::Ok { value },
        (ArmResult::Fail(value), _) | (_, ArmResult::Fail(value)) => Outcome::Fail { value },
        // Only an ok arm cancels a token, so both arms cannot have been canceled.
        (ArmResult::Cancelled, ArmResult::Cancelled) => Outcome::Fail { value: 0 },
    };
    HedgeResult {
        outcome,
        cancelled: cancelled.load(Ordering::Acquire),
    }
}

async fn run(text: &str) -> Result<String, InputError> {
    let mut out = String::new();
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        let (left, right) = parse_line(line, line_no)?;
        let result = hedge(left, right).await;
        let outcome = match result.outcome {
            Outcome::Ok { value } => format!("ok {value}"),
            Outcome::Fail { value } => format!("error {value}"),
        };
        out.push_str(&format!(
            "{line_no} {outcome} cancelled={}\n",
            result.cancelled
        ));
    }
    Ok(out)
}

async fn run_bytes(bytes: Vec<u8>) -> Result<String, InputError> {
    let input = String::from_utf8(bytes).map_err(|_| InputError::InvalidUtf8)?;
    run(&input).await
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut bytes = Vec::new();
    if io::stdin().read_to_end(&mut bytes).is_err() {
        return ExitCode::from(1);
    }
    let output = match run_bytes(bytes).await {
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
#[path = "hedge_tests.rs"]
mod tests;
