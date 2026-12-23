import { expect, test } from "bun:test";
import * as fc from "fast-check";
import { Ring, run, runBytes, type Reply } from "./ring";

function utf8(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

function withByte(text: string, byte: number): Uint8Array {
  return new Uint8Array([...utf8(text), byte]);
}

test("the fixture", () => {
  const input =
    "cap 3\nput 10\nput 20\nput 30\nput 40\ntake\nput 40\ntake\ntake\ntake\nclear\ntake\n";
  const output =
    "put ok\n" +
    "put ok\n" +
    "put ok\n" +
    "put full\n" +
    "take 10\n" +
    "put ok\n" +
    "take 20\n" +
    "take 30\n" +
    "take 40\n" +
    "clear ok\n" +
    "take empty\n";
  expect(run(input)).toEqual({ status: 0, stdout: output, stderr: "" });
});

test("capacities 1 and 2", () => {
  expect(run("cap 1\nput 7\nput 8\ntake\ntake\nput 9\ntake\n")).toEqual({
    status: 0,
    stdout: "put ok\nput full\ntake 7\ntake empty\nput ok\ntake 9\n",
    stderr: "",
  });
  expect(run("cap 2\nput 1\nput 2\nput 3\ntake\nput 3\ntake\ntake\n")).toEqual({
    status: 0,
    stdout: "put ok\nput ok\nput full\ntake 1\nput ok\ntake 2\ntake 3\n",
    stderr: "",
  });
});

test("full, empty, wrap-around and clear sequences", () => {
  expect(run("cap 2\ntake\nput 5\nclear\ntake\nput 6\nput 7\nclear\nput 8\ntake\n")).toEqual({
    status: 0,
    stdout:
      "take empty\nput ok\nclear ok\ntake empty\nput ok\nput ok\nclear ok\nput ok\ntake 8\n",
    stderr: "",
  });
  const ring = new Ring(2);
  expect(ring.put(4)).toEqual({ kind: "put_ok" });
  expect(ring.put(5)).toEqual({ kind: "put_ok" });
  expect(ring.take()).toEqual({ kind: "take", value: 4 });
  expect(ring.put(6)).toEqual({ kind: "put_ok" });
  expect(ring.contents()).toEqual([5, 6]);
  expect(ring.take()).toEqual({ kind: "take", value: 5 });
  expect(ring.clear()).toEqual({ kind: "clear_ok" });
  expect(ring.contents()).toEqual([]);
  expect(ring.put(9)).toEqual({ kind: "put_ok" });
  expect(ring.take()).toEqual({ kind: "take", value: 9 });
});

test("invalid input has no stdout and status 2", () => {
  expect(run("cap 0\nput 1\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: capacity must be positive\n",
  });
  expect(run("cap 1000001\nput 1\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: capacity too large\n",
  });
  expect(run("cap 9007199254740991\nput 1\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: capacity too large\n",
  });
  expect(run("put 1\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: missing cap\n",
  });
  expect(run("cap 2\nput\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: malformed line\n",
  });
  expect(run("cap 2\nput 9007199254740992\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: malformed line\n",
  });
});

type Op = { kind: "put"; value: number } | { kind: "take" } | { kind: "clear" };
type Scenario = { cap: number; ops: Op[] };

interface TestRing {
  put(value: number): Reply;
  take(): Reply;
  clear(): Reply;
  contents(): number[];
}

const opArb: fc.Arbitrary<Op> = fc.oneof(
  fc.record({
    kind: fc.constant("put" as const),
    value: fc.integer({ min: 0, max: Number.MAX_SAFE_INTEGER }),
  }),
  fc.record({ kind: fc.constant("take" as const) }),
  fc.record({ kind: fc.constant("clear" as const) }),
);

const scenarioArb: fc.Arbitrary<Scenario> = fc.record({
  cap: fc.integer({ min: 1, max: 16 }),
  ops: fc.array(opArb, { maxLength: 40 }),
});

function sameReply(a: Reply, b: Reply): boolean {
  if (a.kind !== b.kind) return false;
  if (a.kind === "take" && b.kind === "take") return a.value === b.value;
  return true;
}

function sameItems(a: readonly number[], b: readonly number[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

function agrees(makeRing: (cap: number) => TestRing, cap: number, ops: readonly Op[]): boolean {
  const ring = makeRing(cap);
  const reference: number[] = [];
  for (const op of ops) {
    let expected: Reply;
    let actual: Reply;
    if (op.kind === "put") {
      if (reference.length < cap) {
        reference.push(op.value);
        expected = { kind: "put_ok" };
      } else {
        expected = { kind: "put_full" };
      }
      actual = ring.put(op.value);
    } else if (op.kind === "take") {
      if (reference.length === 0) {
        expected = { kind: "take_empty" };
      } else {
        expected = { kind: "take", value: reference.shift()! };
      }
      actual = ring.take();
    } else {
      reference.length = 0;
      expected = { kind: "clear_ok" };
      actual = ring.clear();
    }
    if (!sameReply(actual, expected)) return false;
    if (!sameItems(ring.contents(), reference)) return false;
  }
  return true;
}

test("random capacities and operation sequences match a plain Vec reference", async () => {
  await fc.assert(
    fc.property(scenarioArb, (scenario) =>
      agrees((cap) => new Ring(cap), scenario.cap, scenario.ops),
    ),
    { seed: 20261222, numRuns: 200 },
  );
});

class BrokenRing implements TestRing {
  private readonly slots: number[];
  private head = 0;
  private length = 0;

  constructor(private readonly cap: number) {
    this.slots = new Array<number>(cap).fill(0);
  }

  put(value: number): Reply {
    if (this.length >= this.cap) return { kind: "put_full" };
    const raw = this.head + this.length;
    const at = raw >= this.cap - 1 ? raw - (this.cap - 1) : raw;
    this.slots[at] = value;
    this.length += 1;
    return { kind: "put_ok" };
  }

  take(): Reply {
    if (this.length === 0) return { kind: "take_empty" };
    const value = this.slots[this.head]!;
    this.head = (this.head + 1) % this.cap;
    this.length -= 1;
    return { kind: "take", value };
  }

  clear(): Reply {
    this.head = 0;
    this.length = 0;
    return { kind: "clear_ok" };
  }

  contents(): number[] {
    const out: number[] = [];
    for (let i = 0; i < this.length; i++) {
      out.push(this.slots[(this.head + i) % this.cap]!);
    }
    return out;
  }
}

test("a broken ring is caught and its witness shrinks", async () => {
  let details: fc.RunDetails<[Scenario]> | undefined;
  const capture: fc.Plugin<[Scenario]> = () => ({
    onAllRunsComplete(runDetails) {
      details = runDetails;
    },
  });
  await fc.assert(
    fc.property(scenarioArb, (scenario) =>
      agrees((cap) => new BrokenRing(cap), scenario.cap, scenario.ops),
    ),
    { seed: 20261222, numRuns: 200, noDefaultPlugins: true, plugins: [capture] },
  );
  expect(details).toBeDefined();
  expect(details?.failed).toBe(true);
  if (!details || !details.failed) {
    throw new Error("expected the broken ring property to fail");
  }
  expect(details.numShrinks).toBeGreaterThan(0);
  expect(details.counterexample).toEqual([
    {
      cap: 2,
      ops: [
        { kind: "put", value: 0 },
        { kind: "put", value: 1 },
      ],
    },
  ]);
});

type ModelAction =
  | { kind: "put"; value: number }
  | { kind: "take" }
  | { kind: "clear" };
type ModelState = { cap: number; items: number[] };

const MODEL_CAP = 3;
const MODEL_ACTIONS: ModelAction[] = [
  { kind: "put", value: 1 },
  { kind: "put", value: 2 },
  { kind: "put", value: 3 },
  { kind: "take" },
  { kind: "clear" },
];

function modelStep(state: ModelState, action: ModelAction): ModelState | null {
  if (action.kind === "put") {
    if (state.items.length >= state.cap) return null;
    return { cap: state.cap, items: [...state.items, action.value] };
  }
  if (action.kind === "take") {
    if (state.items.length === 0) return null;
    return { cap: state.cap, items: state.items.slice(1) };
  }
  return { cap: state.cap, items: [] };
}

function applyAction(ring: TestRing, action: ModelAction): Reply {
  if (action.kind === "put") return ring.put(action.value);
  if (action.kind === "take") return ring.take();
  return ring.clear();
}

function okKind(action: ModelAction): Reply["kind"] {
  if (action.kind === "put") return "put_ok";
  if (action.kind === "take") return "take";
  return "clear_ok";
}

function checkConformance(
  makeRing: (cap: number) => TestRing,
): { states: number; failure: ModelAction[] | null } {
  const initial: ModelState = { cap: MODEL_CAP, items: [] };
  const paths = new Map<string, ModelAction[]>([["", []]]);
  const queue: ModelState[] = [initial];

  for (let q = 0; q < queue.length; q++) {
    const state = queue[q]!;
    const path = paths.get(state.items.join(","))!;
    for (const action of MODEL_ACTIONS) {
      const next = modelStep(state, action);
      const ring = makeRing(MODEL_CAP);
      for (const past of path) {
        const reply = applyAction(ring, past);
        if (reply.kind !== okKind(past)) return { states: paths.size, failure: path };
      }
      if (!sameItems(ring.contents(), state.items)) {
        return { states: paths.size, failure: path };
      }
      const reply = applyAction(ring, action);
      const expectedKind: Reply["kind"] =
        next === null
          ? action.kind === "put"
            ? "put_full"
            : "take_empty"
          : okKind(action);
      const expectedItems = next === null ? state.items : next.items;
      if (reply.kind !== expectedKind || !sameItems(ring.contents(), expectedItems)) {
        return { states: paths.size, failure: [...path, action] };
      }
      if (next !== null) {
        const key = next.items.join(",");
        if (!paths.has(key)) {
          paths.set(key, [...path, action]);
          queue.push(next);
        }
      }
    }
  }
  return { states: paths.size, failure: null };
}

test("finite model (capacity 3, values 1..3) exhaustive conformance", () => {
  const result = checkConformance((cap) => new Ring(cap));
  expect(result.failure).toBeNull();
  expect(result.states).toBe(40);
});

test("exhaustive conformance catches the broken wrap-around ring", () => {
  const result = checkConformance((cap) => new BrokenRing(cap));
  expect(result.failure).not.toBeNull();
});

test("invalid UTF-8 is reported before any line", () => {
  for (const bytes of [
    withByte("cap 2\nput 1\n", 0xff),
    withByte("cap 0\n", 0xff),
  ]) {
    expect(runBytes(bytes)).toEqual({
      status: 2,
      stdout: "",
      stderr: "error: input is not valid UTF-8\n",
    });
  }
});

test("byte order mark and multibyte text are ordinary UTF-8", () => {
  expect(runBytes(utf8("\uFEFFcap 2\nput 1\n"))).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: malformed line\n",
  });
  expect(runBytes(utf8("cap 2\nput café\n"))).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: malformed line\n",
  });
});
