import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

class InputError extends Error {}

export type Report = {
  lines: string[];
  ok: number;
  broken: number;
  unsafe: number;
};

export function render(report: Report): string {
  const body = report.lines.map((line) => `${line}\n`).join("");
  const total = report.lines.length;
  return `${body}${total} links: ${report.ok} ok, ${report.broken} broken, ${report.unsafe} unsafe\n`;
}

type Link = { source: string; target: string };

function parseLink(line: string, lineNo: number): Link {
  const separator = line.indexOf(" -> ");
  if (separator < 0) throw new InputError(`line ${lineNo}: malformed link`);
  const source = line
    .slice(0, separator)
    .replace(/^[ \t\n\f\r]+|[ \t\n\f\r]+$/g, "");
  const target = line
    .slice(separator + 4)
    .replace(/^[ \t\n\f\r]+|[ \t\n\f\r]+$/g, "");
  if (source === "" || target === "" || source.includes("\0") || target.includes("\0")) {
    throw new InputError(`line ${lineNo}: malformed link`);
  }
  return { source, target };
}

function resolve(source: string, target: string): string | null {
  if (target.startsWith("/")) return null;
  const parts: string[] = [];
  const sourceParts = source.split("/");
  sourceParts.pop();
  for (const part of [...sourceParts, ...target.split("/")]) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      if (parts.length === 0) return null;
      parts.pop();
    } else {
      parts.push(part);
    }
  }
  return parts.join("/");
}

function lines(text: string): string[] {
  if (text === "") return [];
  const split = text.split("\n");
  if (split[split.length - 1] === "") split.pop();
  return split.map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line));
}

export function check(root: string): Report {
  let bytes: Uint8Array;
  try {
    bytes = readFileSync(join(root, "links.txt"));
  } catch {
    throw new InputError("cannot read links.txt");
  }
  let manifest: string;
  try {
    manifest = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  } catch {
    throw new InputError("links.txt is not valid UTF-8");
  }

  const report: Report = { lines: [], ok: 0, broken: 0, unsafe: 0 };
  const input = lines(manifest);
  for (let i = 0; i < input.length; i++) {
    const { source, target } = parseLink(input[i], i + 1);
    const relative = resolve(source, target);
    let status: "ok" | "broken" | "unsafe";
    if (relative === null) {
      report.unsafe++;
      status = "unsafe";
    } else if (existsSync(join(root, relative))) {
      report.ok++;
      status = "ok";
    } else {
      report.broken++;
      status = "broken";
    }
    report.lines.push(`${source} -> ${target}: ${status}`);
  }
  return report;
}

export type RunResult = { status: number; stdout: string; stderr: string };

export function run(args: string[]): RunResult {
  if (args.length !== 1 || args[0] === "") {
    return { status: 2, stdout: "", stderr: "error: usage: linkcheck <site>\n" };
  }
  try {
    return { status: 0, stdout: render(check(args[0])), stderr: "" };
  } catch (error) {
    if (!(error instanceof InputError)) throw error;
    return { status: 2, stdout: "", stderr: `error: ${error.message}\n` };
  }
}

// Only the CLI entry point reads argv; `bun test` imports the functions above.
if (import.meta.main) {
  const result = run(process.argv.slice(2));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.status;
}
