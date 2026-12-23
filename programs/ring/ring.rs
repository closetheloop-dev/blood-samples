use std::fmt;
use std::io::{self, Read, Write};
use std::process::ExitCode;

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reply {
    PutOk,
    PutFull,
    Take { value: u64 },
    TakeEmpty,
    ClearOk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputError {
    Malformed { line: usize },
    Capacity { line: usize },
    TooLarge { line: usize },
    MissingCap { line: usize },
    InvalidUtf8,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::Malformed { line } => write!(f, "line {line}: malformed line"),
            InputError::Capacity { line } => {
                write!(f, "line {line}: capacity must be positive")
            }
            InputError::TooLarge { line } => write!(f, "line {line}: capacity too large"),
            InputError::MissingCap { line } => write!(f, "line {line}: missing cap"),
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

struct Ring {
    cap: usize,
    slots: Vec<u64>,
    head: usize,
    len: usize,
}

trait RingBuffer {
    fn put(&mut self, value: u64) -> Reply;
    fn take(&mut self) -> Reply;
    fn clear(&mut self) -> Reply;
    #[cfg(test)]
    fn contents(&self) -> Vec<u64>;
}

impl Ring {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            slots: vec![0; cap],
            head: 0,
            len: 0,
        }
    }
}

impl RingBuffer for Ring {
    fn put(&mut self, value: u64) -> Reply {
        if self.len >= self.cap {
            return Reply::PutFull;
        }
        let at = (self.head + self.len) % self.cap;
        self.slots[at] = value;
        self.len += 1;
        Reply::PutOk
    }

    fn take(&mut self) -> Reply {
        if self.len == 0 {
            return Reply::TakeEmpty;
        }
        let value = self.slots[self.head];
        self.head = (self.head + 1) % self.cap;
        self.len -= 1;
        Reply::Take { value }
    }

    fn clear(&mut self) -> Reply {
        self.head = 0;
        self.len = 0;
        Reply::ClearOk
    }

    #[cfg(test)]
    fn contents(&self) -> Vec<u64> {
        (0..self.len)
            .map(|i| self.slots[(self.head + i) % self.cap])
            .collect()
    }
}

fn run(text: &str) -> Result<String, InputError> {
    let mut out = String::new();
    let mut ring: Option<Ring> = None;
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        let parts: Vec<&str> = line.split_ascii_whitespace().collect();
        match parts.as_slice() {
            ["cap", cap_text] => {
                let cap = parse_value(cap_text, line_no)?;
                if cap == 0 {
                    return Err(InputError::Capacity { line: line_no });
                }
                if cap > 1_000_000 {
                    return Err(InputError::TooLarge { line: line_no });
                }
                ring = Some(Ring::new(cap as usize));
            }
            ["put", value_text] => {
                let value = parse_value(value_text, line_no)?;
                let Some(buffer) = ring.as_mut() else {
                    return Err(InputError::MissingCap { line: line_no });
                };
                match buffer.put(value) {
                    Reply::PutFull => out.push_str("put full\n"),
                    _ => out.push_str("put ok\n"),
                }
            }
            ["take"] => {
                let Some(buffer) = ring.as_mut() else {
                    return Err(InputError::MissingCap { line: line_no });
                };
                match buffer.take() {
                    Reply::Take { value } => out.push_str(&format!("take {value}\n")),
                    _ => out.push_str("take empty\n"),
                }
            }
            ["clear"] => {
                let Some(buffer) = ring.as_mut() else {
                    return Err(InputError::MissingCap { line: line_no });
                };
                let _ = buffer.clear();
                out.push_str("clear ok\n");
            }
            _ => return Err(InputError::Malformed { line: line_no }),
        }
    }
    Ok(out)
}

fn run_bytes(bytes: Vec<u8>) -> Result<String, InputError> {
    let input = String::from_utf8(bytes).map_err(|_| InputError::InvalidUtf8)?;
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
#[path = "ring_tests.rs"]
mod tests;
