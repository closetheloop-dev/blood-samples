import { expect, test } from "bun:test";
import { discountFor, roundHalfUp, run, runBytes } from "./bill";

function utf8(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

function withByte(text: string, byte: number): Uint8Array {
  return new Uint8Array([...utf8(text), byte]);
}

test("the sample invoices", () => {
  expect(run("team 5 SAVE15\nbasic 3\nteam 2 CREDIT500\n")).toEqual({
    status: 0,
    stdout:
      '{"subtotal":5000,"discount":750,"tax":850,"total":5100}\n' +
      '{"subtotal":3100,"discount":0,"tax":620,"total":3720}\n' +
      '{"subtotal":5000,"discount":500,"tax":900,"total":5400}\n',
    stderr: "",
  });
});

test("no coupon and each coupon", () => {
  expect(run("basic 1\n")).toEqual({
    status: 0,
    stdout: '{"subtotal":1500,"discount":0,"tax":300,"total":1800}\n',
    stderr: "",
  });
  expect(run("pro 4 SAVE15\n")).toEqual({
    status: 0,
    stdout: '{"subtotal":4000,"discount":600,"tax":680,"total":4080}\n',
    stderr: "",
  });
  expect(run("team 6 CREDIT500\n")).toEqual({
    status: 0,
    stdout: '{"subtotal":5900,"discount":500,"tax":1080,"total":6480}\n',
    stderr: "",
  });
  expect(discountFor("SAVE15", 4000)).toBe(600);
  expect(discountFor("CREDIT500", 1500)).toBe(500);
  expect(discountFor("CREDIT500", 300)).toBe(300);
});

test("seat limit", () => {
  expect(run("basic 1000000\n")).toEqual({
    status: 0,
    stdout: '{"subtotal":800000700,"discount":0,"tax":160000140,"total":960000840}\n',
    stderr: "",
  });
  for (const input of [
    "basic 1000001\n",
    "basic 99999999999999999999\n",
    "basic 9007199254740991\n",
  ]) {
    expect(run(input)).toEqual({
      status: 2,
      stdout: "",
      stderr: "error: line 1: too many seats\n",
    });
  }
});

test("tax rounding at a half cent", () => {
  expect(roundHalfUp(50, 100)).toBe(1);
  expect(roundHalfUp(49, 100)).toBe(0);
  expect(roundHalfUp(150, 100)).toBe(2);
  expect(roundHalfUp(2 * 20, 100)).toBe(0);
  expect(roundHalfUp(3 * 20, 100)).toBe(1);
});

test("each bad line has its own message", () => {
  const cases: [string, string][] = [
    ["gold 2\n", "error: line 1: unknown plan\n"],
    ["basic\n", "error: line 1: malformed line\n"],
    ["basic two\n", "error: line 1: malformed line\n"],
    ["basic 0\n", "error: line 1: zero seats\n"],
    ["basic 2 BOGUS\n", "error: line 1: unknown coupon\n"],
    ["basic 2 SAVE15 extra\n", "error: line 1: malformed line\n"],
    ["basic 2\ngold 2\n", "error: line 2: unknown plan\n"],
    ["basic 2\n\n", "error: line 2: malformed line\n"],
  ];
  for (const [input, stderr] of cases) {
    expect(run(input)).toEqual({ status: 2, stdout: "", stderr });
  }
});

test("empty and late-bad input have no partial output", () => {
  expect(run("")).toEqual({ status: 0, stdout: "", stderr: "" });
  expect(run("basic 2\ngold 2\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: unknown plan\n",
  });
});

test("invalid UTF-8 is reported before any line", () => {
  for (const bytes of [withByte("basic 1\n", 0xff), withByte("gold 2\n", 0xff)]) {
    expect(runBytes(bytes)).toEqual({
      status: 2,
      stdout: "",
      stderr: "error: input is not valid UTF-8\n",
    });
  }
});

test("byte order mark and multibyte text are ordinary UTF-8", () => {
  expect(runBytes(utf8("\uFEFFbasic 1\n"))).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: unknown plan\n",
  });
  expect(runBytes(utf8("basic 1 café\n"))).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: unknown coupon\n",
  });
});
