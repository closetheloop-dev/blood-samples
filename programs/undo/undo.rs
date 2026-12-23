use std::fmt;
use std::io::{self, Read, Write};
use std::process::ExitCode;

enum Change {
    Append { text: String },
    Delete { at: usize },
    Undo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputError {
    Malformed { line: usize },
    NoLine { at: usize },
    InvalidUtf8,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::Malformed { line } => write!(f, "line {line}: malformed command"),
            InputError::NoLine { at } => write!(f, "no line {at}"),
            InputError::InvalidUtf8 => f.write_str("input is not valid UTF-8"),
        }
    }
}

impl std::error::Error for InputError {}

fn parse_change(line: &str, line_no: usize) -> Result<Change, InputError> {
    if line == "u" {
        return Ok(Change::Undo);
    }
    if let Some(text) = line.strip_prefix("+ ")
        && !text.is_empty()
    {
        return Ok(Change::Append {
            text: text.to_owned(),
        });
    }
    if let Some(rest) = line.strip_prefix("- ") {
        let digits = match rest.strip_prefix('+') {
            Some(stripped) => stripped,
            None => rest,
        };
        if digits.len() <= 9
            && let Ok(at) = rest.parse::<usize>()
        {
            return Ok(Change::Delete { at });
        }
    }
    Err(InputError::Malformed { line: line_no })
}

struct Editor {
    lines: Vec<String>,
    undo: Vec<Vec<String>>,
}

impl Editor {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            undo: Vec::new(),
        }
    }

    fn snapshot(&mut self) {
        // Rust's clone deep-copies every String; TypeScript's `[...lines]` shares immutable strings.
        self.undo.push(self.lines.clone());
    }

    fn apply(&mut self, change: Change) -> Result<(), InputError> {
        match change {
            Change::Undo => {
                self.lines = self.undo.pop().unwrap_or_default();
                Ok(())
            }
            Change::Append { text } => {
                self.snapshot();
                self.lines.push(text);
                Ok(())
            }
            Change::Delete { at } => {
                if at >= self.lines.len() {
                    return Err(InputError::NoLine { at });
                }
                self.snapshot();
                let _ = self.lines.remove(at);
                Ok(())
            }
        }
    }

    fn render(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str("versions ");
        out.push_str(&self.undo.len().to_string());
        out.push('\n');
        out
    }
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    // `str::lines` keeps a final `\r` that has no `\n`, so strip it explicitly.
    text.split_terminator('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

fn run(text: &str) -> Result<String, InputError> {
    let mut editor = Editor::new();
    for (index, line) in lines(text).enumerate() {
        let line_no = index + 1;
        let change = parse_change(line, line_no)?;
        editor.apply(change)?;
    }
    Ok(editor.render())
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
#[path = "undo_tests.rs"]
mod tests;
