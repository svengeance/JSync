import { test } from "node:test";
import assert from "node:assert/strict";
import { readGuideFile, savedGuide, rememberGuide } from "../web/guide.mjs";

test("file selection and dropping preserve Japanese text and tabs", async () => {
  const text = "JSync/1\tXs0Lxif1u9E\n0\tSea\t海|うみ|umi|sea";
  const file = new File(["\uFEFF", text], "practice.jsync");
  assert.equal(await readGuideFile(file), text);
});

test("rejects empty, oversized and non-UTF-8 files", async () => {
  for (const data of [" \t", new Uint8Array(262145), new Uint8Array([255])]) {
    await assert.rejects(readGuideFile(new File([data], "bad.jsync")));
  }
});

test("removing a remembered guide preserves unrelated browser storage", () => {
  const values = new Map([["theme", "dark"]]);
  const storage = {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, text) => values.set(key, text),
    removeItem: (key) => values.delete(key),
  };
  assert.equal(savedGuide(storage), null);
  rememberGuide(storage, "practice");
  assert.equal(savedGuide(storage), "practice");
  rememberGuide(storage, "");
  assert.deepEqual([...values], [["theme", "dark"]]);
});
