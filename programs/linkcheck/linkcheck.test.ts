import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { check, run } from "./linkcheck";

function utf8(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

function tempSite(files: Record<string, string | Uint8Array>): string {
  const root = mkdtempSync(join(tmpdir(), "linkcheck-"));
  for (const [name, text] of Object.entries(files)) {
    const path = join(root, name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
  return root;
}

test("the fixture site", () => {
  const site = join(import.meta.dir, "fixtures", "site");
  expect(run([site])).toEqual({
    status: 0,
    stdout:
      "index.html -> about.html: ok\n" +
      "index.html -> missing.html: broken\n" +
      "about.html -> index.html: ok\n" +
      "about.html -> ../outside.html: unsafe\n" +
      "4 links: 2 ok, 1 broken, 1 unsafe\n",
    stderr: "",
  });
});

test("a link into a subdirectory", () => {
  const root = tempSite({
    "links.txt": "pages/index.html -> ../images/pic.png\n",
    "pages/index.html": "",
    "images/pic.png": "",
  });
  try {
    expect(run([root])).toEqual({
      status: 0,
      stdout: "pages/index.html -> ../images/pic.png: ok\n1 links: 1 ok, 0 broken, 0 unsafe\n",
      stderr: "",
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("an escaping target whose file exists is unsafe", () => {
  const base = mkdtempSync(join(tmpdir(), "linkcheck-"));
  const root = join(base, "site");
  mkdirSync(root);
  writeFileSync(join(base, "outside.html"), "outside");
  writeFileSync(join(root, "links.txt"), "about.html -> ../outside.html\n");
  try {
    expect(run([root])).toEqual({
      status: 0,
      stdout: "about.html -> ../outside.html: unsafe\n1 links: 0 ok, 0 broken, 1 unsafe\n",
      stderr: "",
    });
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
});

test("an empty manifest", () => {
  const root = tempSite({ "links.txt": "" });
  try {
    expect(run([root])).toEqual({
      status: 0,
      stdout: "0 links: 0 ok, 0 broken, 0 unsafe\n",
      stderr: "",
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a malformed line", () => {
  const root = tempSite({ "links.txt": "index.html about.html\n" });
  try {
    expect(run([root])).toEqual({
      status: 2,
      stdout: "",
      stderr: "error: line 1: malformed link\n",
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a missing manifest is an error", () => {
  const root = mkdtempSync(join(tmpdir(), "linkcheck-"));
  try {
    expect(() => check(root)).toThrow("cannot read links.txt");
    expect(run([root])).toEqual({
      status: 2,
      stdout: "",
      stderr: "error: cannot read links.txt\n",
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("an invalid UTF-8 manifest is an error", () => {
  for (const bytes of [
    new Uint8Array([...utf8("index.html -> about.html\n"), 0xff]),
    new Uint8Array([...utf8("not a link\n"), 0xff]),
  ]) {
    const root = tempSite({ "links.txt": bytes, "about.html": "" });
    try {
      expect(run([root])).toEqual({
        status: 2,
        stdout: "",
        stderr: "error: links.txt is not valid UTF-8\n",
      });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }
});

test("a byte order mark is an ordinary character", () => {
  const root = tempSite({
    "links.txt": "\uFEFFindex.html -> about.html\n",
    "about.html": "",
  });
  try {
    expect(run([root])).toEqual({
      status: 0,
      stdout: "\uFEFFindex.html -> about.html: ok\n1 links: 1 ok, 0 broken, 0 unsafe\n",
      stderr: "",
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("valid multibyte text in link names works", () => {
  const root = tempSite({
    "links.txt": "café.html -> naïve.html\n",
    "naïve.html": "",
  });
  try {
    expect(run([root])).toEqual({
      status: 0,
      stdout: "café.html -> naïve.html: ok\n1 links: 1 ok, 0 broken, 0 unsafe\n",
      stderr: "",
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a NUL byte in a source or target is a malformed line", () => {
  const cases: [string, number][] = [
    ["in\0dex.html -> about.html\n", 1],
    ["index.html -> about\0.html\n", 1],
    ["index.html -> about.html\nin\0dex.html -> about.html\n", 2],
  ];
  for (const [text, line] of cases) {
    const root = tempSite({ "links.txt": text, "about.html": "" });
    try {
      expect(run([root])).toEqual({
        status: 2,
        stdout: "",
        stderr: `error: line ${line}: malformed link\n`,
      });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }
});
