export type Reply =
  | { kind: "put_ok" }
  | { kind: "put_full" }
  | { kind: "take"; value: number }
  | { kind: "take_empty" }
  | { kind: "clear_ok" };

class InputError extends Error {}

function parseValue(text: string, lineNo: number): number {
  if (!/^\+?\d+$/.test(text)) throw new InputError(`line ${lineNo}: malformed line`);
  const value = BigInt(text);
  if (value > BigInt(Number.MAX_SAFE_INTEGER)) {
    throw new InputError(`line ${lineNo}: malformed line`);
  }
  return Number(value);
}

export class Ring {
  private readonly cap: number;
  private readonly slots: number[];
  private head = 0;
  private len = 0;

  constructor(cap: number) {
    this.cap = cap;
    this.slots = new Array<number>(cap).fill(0);
  }

  put(value: number): Reply {
    if (this.len >= this.cap) return { kind: "put_full" };
    const at = (this.head + this.len) % this.cap;
    this.slots[at] = value;
    this.len += 1;
    return { kind: "put_ok" };
  }

  take(): Reply {
    if (this.len === 0) return { kind: "take_empty" };
    const value = this.slots[this.head]!;
    this.head = (this.head + 1) % this.cap;
    this.len -= 1;
    return { kind: "take", value };
  }

  clear(): Reply {
    this.head = 0;
    this.len = 0;
    return { kind: "clear_ok" };
  }

  contents(): number[] {
    const out: number[] = [];
    for (let i = 0; i < this.len; i++) {
      out.push(this.slots[(this.head + i) % this.cap]!);
    }
    return out;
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
  const out: string[] = [];
  const input = lines(text);
  let ring: Ring | undefined;
  try {
    for (let i = 0; i < input.length; i++) {
      const lineNo = i + 1;
      const parts = input[i]
        .split(/[ \t\n\f\r]+/)
        .filter((part) => part.length > 0);
      if (parts.length === 2 && parts[0] === "cap") {
        const cap = parseValue(parts[1], lineNo);
        if (cap === 0) throw new InputError(`line ${lineNo}: capacity must be positive`);
        if (cap > 1_000_000) throw new InputError(`line ${lineNo}: capacity too large`);
        ring = new Ring(cap);
      } else if (parts.length === 2 && parts[0] === "put") {
        const value = parseValue(parts[1], lineNo);
        if (!ring) throw new InputError(`line ${lineNo}: missing cap`);
        out.push(ring.put(value).kind === "put_ok" ? "put ok" : "put full");
      } else if (parts.length === 1 && parts[0] === "take") {
        if (!ring) throw new InputError(`line ${lineNo}: missing cap`);
        const reply = ring.take();
        out.push(reply.kind === "take" ? `take ${reply.value}` : "take empty");
      } else if (parts.length === 1 && parts[0] === "clear") {
        if (!ring) throw new InputError(`line ${lineNo}: missing cap`);
        ring.clear();
        out.push("clear ok");
      } else {
        throw new InputError(`line ${lineNo}: malformed line`);
      }
    }
  } catch (error) {
    if (!(error instanceof InputError)) throw error;
    return { status: 2, stdout: "", stderr: `error: ${error.message}\n` };
  }
  return { status: 0, stdout: out.map((line) => `${line}\n`).join(""), stderr: "" };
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

// Only the CLI entry point reads stdin; `bun test` imports the functions above.
if (import.meta.main) {
  const result = runBytes(new Uint8Array(await Bun.stdin.arrayBuffer()));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.status;
}
