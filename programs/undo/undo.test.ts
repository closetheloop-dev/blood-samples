import { expect, test } from "bun:test";
import { Editor, run } from "./undo";

test("the sample", () => {
  expect(run("+ milk\n+ bread\n+ eggs\n- 1\nu\n+ jam\n")).toEqual({
    status: 0,
    stdout: "milk\nbread\neggs\njam\nversions 4\n",
    stderr: "",
  });
});

test("undo with empty history", () => {
  expect(run("u\n")).toEqual({ status: 0, stdout: "versions 0\n", stderr: "" });
});

test("consecutive undos", () => {
  expect(run("+ a\n+ b\n+ c\nu\nu\n")).toEqual({
    status: 0,
    stdout: "a\nversions 1\n",
    stderr: "",
  });
});

test("deleting first and last lines", () => {
  expect(run("+ a\n+ b\n+ c\n- 2\n- 0\n")).toEqual({
    status: 0,
    stdout: "b\nversions 5\n",
    stderr: "",
  });
});

test("restored snapshot keeps its original text after later edits", () => {
  expect(run("+ original\n- 0\nu\n")).toEqual({
    status: 0,
    stdout: "original\nversions 1\n",
    stderr: "",
  });
});

test("failed delete leaves document and history untouched", () => {
  const editor = new Editor();
  editor.apply({ kind: "append", text: "a" });
  editor.apply({ kind: "append", text: "b" });
  const before = editor.render();
  expect(() => editor.apply({ kind: "delete", at: 9 })).toThrow("no line 9");
  expect(editor.render()).toBe(before);
  expect(editor.undo.length).toBe(2);
});

test("bad commands and missing lines error with no stdout", () => {
  expect(run("+ a\nwat\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: malformed command\n",
  });
  expect(run("+ a\n- 9007199254740993\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: malformed command\n",
  });
  expect(run("+ a\n- 100000000\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: no line 100000000\n",
  });
  expect(run("+ a\n- 9\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: no line 9\n",
  });
});

test("double plus delete is malformed", () => {
  expect(run("+ a\n- ++1\n")).toEqual({
    status: 2,
    stdout: "",
    stderr: "error: line 2: malformed command\n",
  });
});
