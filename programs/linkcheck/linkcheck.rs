use std::fmt;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputError {
    Usage,
    ReadManifest,
    InvalidUtf8,
    Malformed { line: usize },
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::Usage => f.write_str("usage: linkcheck <site>"),
            InputError::ReadManifest => f.write_str("cannot read links.txt"),
            InputError::InvalidUtf8 => f.write_str("links.txt is not valid UTF-8"),
            InputError::Malformed { line } => write!(f, "line {line}: malformed link"),
        }
    }
}

impl std::error::Error for InputError {}

/// Blood declares filesystem access with `needs { std.sys.Fs }` and tests `provide` an in-memory
/// implementation. In Rust a small trait does the same: production uses `RealFs`, tests use `MemFs`.
trait Fs {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    fn exists(&self, path: &Path) -> bool;
}

struct RealFs;

impl Fs for RealFs {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Report {
    lines: Vec<String>,
    ok: usize,
    broken: usize,
    unsafe_count: usize,
}

impl Report {
    fn render(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str(&format!(
            "{} links: {} ok, {} broken, {} unsafe\n",
            self.lines.len(),
            self.ok,
            self.broken,
            self.unsafe_count
        ));
        out
    }
}

struct Link<'a> {
    source: &'a str,
    target: &'a str,
}

fn parse_link(line: &str, line_no: usize) -> Result<Link<'_>, InputError> {
    let Some((source, target)) = line.split_once(" -> ") else {
        return Err(InputError::Malformed { line: line_no });
    };
    let source = source.trim_ascii();
    let target = target.trim_ascii();
    if source.is_empty() || target.is_empty() || source.contains('\0') || target.contains('\0') {
        return Err(InputError::Malformed { line: line_no });
    }
    Ok(Link { source, target })
}

/// Returns the normalized path relative to the site root, or None when it escapes.
fn resolve(source: &str, target: &str) -> Option<String> {
    if target.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    let mut source_parts: Vec<&str> = source.split('/').collect();
    source_parts.pop();
    for part in source_parts.into_iter().chain(target.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// Checks every link in `<root>/links.txt`; unsafe links never touch the filesystem.
fn check(root: &str, fs: &impl Fs) -> Result<Report, InputError> {
    let manifest_path = Path::new(root).join("links.txt");
    let bytes = fs
        .read(&manifest_path)
        .map_err(|_| InputError::ReadManifest)?;
    let manifest = String::from_utf8(bytes).map_err(|_| InputError::InvalidUtf8)?;
    let mut report = Report {
        lines: Vec::new(),
        ok: 0,
        broken: 0,
        unsafe_count: 0,
    };
    for (index, line) in manifest.lines().enumerate() {
        let line_no = index + 1;
        let link = parse_link(line, line_no)?;
        let status = match resolve(link.source, link.target) {
            None => {
                report.unsafe_count += 1;
                "unsafe"
            }
            Some(relative) => {
                let path = Path::new(root).join(relative);
                if fs.exists(&path) {
                    report.ok += 1;
                    "ok"
                } else {
                    report.broken += 1;
                    "broken"
                }
            }
        };
        report
            .lines
            .push(format!("{} -> {}: {status}", link.source, link.target));
    }
    Ok(report)
}

fn run_with(args: &[String], fs: &impl Fs) -> Result<String, InputError> {
    match args {
        [root] if !root.is_empty() => Ok(check(root, fs)?.render()),
        _ => Err(InputError::Usage),
    }
}

fn run(args: &[String]) -> Result<String, InputError> {
    run_with(args, &RealFs)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let output = match run(&args) {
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
#[path = "linkcheck_tests.rs"]
mod tests;
