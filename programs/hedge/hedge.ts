export type Arm =
  | { kind: "hang" }
  | { kind: "ok"; value: number }
  | { kind: "fail"; value: number };

export type Outcome =
  | { kind: "ok"; value: number }
  | { kind: "fail"; value: number };

export type HedgeResult = { outcome: Outcome; cancelled: number };

class ArmError extends Error {
  constructor(readonly value: number) {
    super(`arm failed: ${value}`);
  }
}

class InputError extends Error {}

function parseValue(text: string, lineNo: number): number {
  if (!/^\+?\d+$/.test(text)) throw new InputError(`line ${lineNo}: malformed line`);
  const value = Number(text);
  if (!Number.isSafeInteger(value)) throw new InputError(`line ${lineNo}: malformed line`);
  return value;
}

function parseArm(text: string, lineNo: number): Arm {
  const parts = text
    .split(/[ \t\n\f\r]+/)
    .filter((part) => part.length > 0);
  if (parts.length === 1 && parts[0] === "hang") return { kind: "hang" };
  if (parts.length === 2 && (parts[0] === "ok" || parts[0] === "fail")) {
    return { kind: parts[0], value: parseValue(parts[1], lineNo) };
  }
  throw new InputError(`line ${lineNo}: malformed line`);
}

function parseLine(line: string, lineNo: number): [Arm, Arm] {
  const parts = line.split("|");
  if (parts.length !== 2) throw new InputError(`line ${lineNo}: malformed line`);
  const left = parseArm(parts[0], lineNo);
  const right = parseArm(parts[1], lineNo);
  const leftOk = left.kind === "ok";
  const rightOk = right.kind === "ok";
  if (leftOk && rightOk) throw new InputError(`line ${lineNo}: two ok arms`);
  if ((left.kind === "hang" || right.kind === "hang") && !leftOk && !rightOk) {
    throw new InputError(`line ${lineNo}: hang without ok`);
  }
  return [left, right];
}

function runArm(arm: Arm, signal: AbortSignal, onCancel: () => void): Promise<number> {
  if (arm.kind === "ok") return Promise.resolve(arm.value);
  if (arm.kind === "fail") return Promise.reject(new ArmError(arm.value));
  return new Promise<number>((resolve) => {
    const cancel = () => {
      onCancel();
      resolve(0);
    };
    if (signal.aborted) cancel();
    else signal.addEventListener("abort", cancel, { once: true });
  });
}

export function hedge(left: Arm, right: Arm): Promise<HedgeResult> {
  const controllers = [new AbortController(), new AbortController()];
  let cancelled = 0;
  const failures: Array<number | undefined> = [undefined, undefined];
  let failed = 0;
  const arms = [left, right];
  const tasks = arms.map((arm, index) =>
    runArm(arm, controllers[index].signal, () => {
      cancelled += 1;
    }),
  );

  return new Promise<HedgeResult>((resolve) => {
    let settled = false;

    const finishOk = (value: number, winner: number) => {
      settled = true;
      controllers[1 - winner].abort();
      // Abort the sibling, then wait for its cleanup before returning.
      void Promise.allSettled(tasks).then(() => {
        resolve({ outcome: { kind: "ok", value }, cancelled });
      });
    };

    tasks.forEach((task, index) => {
      task.then(
        (value) => {
          if (!settled) finishOk(value, index);
        },
        (error: unknown) => {
          if (!(error instanceof ArmError)) throw error;
          if (settled) return;
          failures[index] = error.value;
          failed += 1;
          if (failed === 2) {
            settled = true;
            resolve({
              outcome: { kind: "fail", value: failures[0]! },
              cancelled,
            });
          }
        },
      );
    });
  });
}

function lines(text: string): string[] {
  if (text === "") return [];
  const split = text.split("\n");
  if (split[split.length - 1] === "") split.pop();
  return split.map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line));
}

export type RunResult = { status: number; stdout: string; stderr: string };

export async function run(text: string): Promise<RunResult> {
  const out: string[] = [];
  const input = lines(text);
  try {
    for (let i = 0; i < input.length; i++) {
      const [left, right] = parseLine(input[i], i + 1);
      const result = await hedge(left, right);
      const outcome =
        result.outcome.kind === "ok"
          ? `ok ${result.outcome.value}`
          : `error ${result.outcome.value}`;
      out.push(`${i + 1} ${outcome} cancelled=${result.cancelled}`);
    }
  } catch (error) {
    if (!(error instanceof InputError)) throw error;
    return { status: 2, stdout: "", stderr: `error: ${error.message}\n` };
  }
  return { status: 0, stdout: out.map((line) => `${line}\n`).join(""), stderr: "" };
}

export async function runBytes(bytes: Uint8Array): Promise<RunResult> {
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
  const result = await runBytes(new Uint8Array(await Bun.stdin.arrayBuffer()));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.status;
}
