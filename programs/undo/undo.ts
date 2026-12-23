export type Change =
  | { kind: "append"; text: string }
  | { kind: "delete"; at: number }
  | { kind: "undo" };

class InputError extends Error {}

function parseChange(line: string, lineNo: number): Change {
  if (line === "u") return { kind: "undo" };
  if (line.startsWith("+ ") && line.length > 2) {
    return { kind: "append", text: line.slice(2) };
  }
  if (line.startsWith("- ")) {
    const rest = line.slice(2);
    const digits = rest.startsWith("+") ? rest.slice(1) : rest;
    if (/^\d+$/.test(digits) && digits.length <= 9) {
      return { kind: "delete", at: Number(digits) };
    }
  }
  throw new InputError(`line ${lineNo}: malformed command`);
}

export class Editor {
  lines: string[] = [];
  undo: string[][] = [];

  private snapshot() {
    // Shallow array copy: immutable strings are safe to share.
    this.undo.push([...this.lines]);
  }

  apply(change: Change): void {
    if (change.kind === "undo") {
      this.lines = this.undo.pop() ?? [];
      return;
    }
    if (change.kind === "delete") {
      if (change.at >= this.lines.length) throw new InputError(`no line ${change.at}`);
      this.snapshot();
      this.lines.splice(change.at, 1);
      return;
    }
    this.snapshot();
    this.lines.push(change.text);
  }

  render(): string {
    const lines = this.lines.map((line) => `${line}\n`).join("");
    return `${lines}versions ${this.undo.length}\n`;
  }
}

function lines(text: string): string[] {
  if (text === "") return [];
  const split = text.split("\n");
  if (split[split.length - 1] === "") split.pop();
  return split.map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line));
}

export type RunResult = { status: number; stdout: string; stderr: string };

export function run(text: string): RunResult {
  const editor = new Editor();
  const input = lines(text);
  for (let i = 0; i < input.length; i++) {
    try {
      editor.apply(parseChange(input[i], i + 1));
    } catch (error) {
      if (!(error instanceof InputError)) throw error;
      return { status: 2, stdout: "", stderr: `error: ${error.message}\n` };
    }
  }
  return { status: 0, stdout: editor.render(), stderr: "" };
}

export function runBytes(bytes: Uint8Array): RunResult {
  let text: string;
  try {
    text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  } catch {
    return { status: 2, stdout: "", stderr: "error: input is not valid UTF-8\n" };
  }
  return run(text);
}

// Only the CLI entry point reads stdin; `bun test` imports the classes above.
if (import.meta.main) {
  const result = runBytes(new Uint8Array(await Bun.stdin.arrayBuffer()));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.status;
}
