import { expect, test } from "bun:test";
import * as fc from "fast-check";
import {
  MemFs,
  add,
  commutes,
  run,
  section07Closures,
  section14Tasks,
  section18Testing,
  writeReadFs,
} from "./tour";

test("plain assertions", () => {
  expect(add(3, 5)).toBe(8);
  expect(commutes(17, 25)).toBe(true);
});

test("provided services stay in memory", () => {
  const fs = new MemFs();
  expect(writeReadFs(fs, "hello")).toBe("hello");
  expect(fs.readText("/note.txt")).toBe("hello");
  expect(() => fs.readText("/missing")).toThrow();
});

test("property: addition commutes", () => {
  fc.assert(
    fc.property(
      fc.integer({ min: 0, max: Number.MAX_SAFE_INTEGER }),
      fc.integer({ min: 0, max: Number.MAX_SAFE_INTEGER }),
      (a, b) => commutes(a, b),
    ),
    { seed: 20261222, numRuns: 100 },
  );
});

test("deterministic concurrency", async () => {
  const [a, b] = await Promise.all([Promise.resolve(2 + 3), Promise.resolve(4 * 5)]);
  expect([a, b]).toEqual([5, 20]);
  const got = await Promise.any([
    Promise.reject(new Error("failed arm")),
    Promise.resolve(41),
  ]);
  expect(got).toBe(41);
});

test("all sections and single section output", async () => {
  const all = await run([]);
  expect(all.status).toBe(0);
  expect(all.stderr).toBe("");
  expect(all.stdout.startsWith("== 1. Values and strings ==\n")).toBe(true);
  expect(all.stdout.endsWith("deterministic tasks = 5, 20\n")).toBe(true);
  const one = await run(["7"]);
  expect(one).toEqual({ status: 0, stdout: section07Closures(), stderr: "" });
  expect(await run(["+7"])).toEqual(one);
  expect(await run(["0"])).toEqual({
    status: 2,
    stdout: "",
    stderr: "usage: tour [section 1..18]\n",
  });
  expect(await run(["bad"])).toEqual({
    status: 2,
    stdout: "",
    stderr: "usage: tour [section 1..18]\n",
  });
});

test("concurrency and testing sections are repeatable", async () => {
  const first = await section14Tasks();
  expect(first).toContain("all = 5, 20\n");
  expect(first).toContain("race_ok = 41, race = 9\n");
  expect(await section14Tasks()).toBe(first);
  const testing = await section18Testing();
  expect(testing).toContain("provided fs = hello\n");
  expect(await section18Testing()).toBe(testing);
});
