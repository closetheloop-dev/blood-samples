import { expect, test } from "bun:test";
import { hedge, run } from "./hedge";

const exampleInput = "hang | ok 42\nfail 7 | ok 31\nok 55 | fail 8\nfail 8 | fail 9\n";
const exampleOutput =
  "1 ok 42 cancelled=1\n" +
  "2 ok 31 cancelled=0\n" +
  "3 ok 55 cancelled=0\n" +
  "4 error 8 cancelled=0\n";

test("the four cases", async () => {
  expect(await run(exampleInput)).toEqual({ status: 0, stdout: exampleOutput, stderr: "" });
});

test("rejected inputs", async () => {
  const cases: [string, string][] = [
    ["ok 1 | ok 2\n", "error: line 1: two ok arms\n"],
    ["hang | fail 3\n", "error: line 1: hang without ok\n"],
    ["fail 3 | hang\n", "error: line 1: hang without ok\n"],
    ["hang | hang\n", "error: line 1: hang without ok\n"],
    ["what\n", "error: line 1: malformed line\n"],
    ["ok x | fail 1\n", "error: line 1: malformed line\n"],
  ];
  for (const [input, stderr] of cases) {
    expect(await run(input)).toEqual({ status: 2, stdout: "", stderr });
  }
});

test("value range", async () => {
  expect(await run("ok 9007199254740992 | hang\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 1: malformed line\n",
  });
  expect(await run("ok 9007199254740991 | hang\n")).toEqual({
    status: 0,
    stdout: "1 ok 9007199254740991 cancelled=1\n",
    stderr: "",
  });
});

test("all fail uses source order", async () => {
  expect(await run("fail 9 | fail 8\n")).toEqual({
    status: 0,
    stdout: "1 error 9 cancelled=0\n",
    stderr: "",
  });
  expect(await run("fail 8 | fail 9\n")).toEqual({
    status: 0,
    stdout: "1 error 8 cancelled=0\n",
    stderr: "",
  });
});

test("cancellation counter is 1 when hedge returns", async () => {
  expect(await hedge({ kind: "hang" }, { kind: "ok", value: 42 })).toEqual({
    outcome: { kind: "ok", value: 42 },
    cancelled: 1,
  });
  expect(await hedge({ kind: "ok", value: 55 }, { kind: "hang" })).toEqual({
    outcome: { kind: "ok", value: 55 },
    cancelled: 1,
  });
  expect(await hedge({ kind: "fail", value: 7 }, { kind: "ok", value: 31 })).toEqual({
    outcome: { kind: "ok", value: 31 },
    cancelled: 0,
  });
});

test("repeating the calls gives identical results", async () => {
  const first = await run(exampleInput);
  expect(first).toEqual({ status: 0, stdout: exampleOutput, stderr: "" });
  for (let i = 0; i < 100; i++) {
    expect(await run(exampleInput)).toEqual(first);
  }
});
