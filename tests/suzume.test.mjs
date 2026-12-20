import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { guideRows } from "../web/suzume.mjs";
import { VIDEO_ID } from "../web/youtube.mjs";

const sample = (name) =>
  readFileSync(new URL("../samples/" + name, import.meta.url), "utf8");

test("a guide can be read directly, including multi-screen sentences", () => {
  const text =
    "JSync/1\t" +
    VIDEO_ID +
    "\r\n" +
    "906,1053\tThe sea is blue.\t海は|うみは|umi wa|sea\t青い|あおい|aoi|blue\r\n";
  assert.deepEqual(guideRows(text), [
    {
      time: 37750,
      japanese: "海は青い",
      english: "The sea is blue.",
      words: [
        ["海は", "うみは", "umi wa", "sea"],
        ["青い", "あおい", "aoi", "blue"],
      ],
    },
  ]);
});

test("the bundled guide covers the official video in order and skips gaps", () => {
  const [header, ...sentences] = sample("suzume.jsync").trim().split(/\r?\n/);
  assert.equal(header, "JSync/1\t" + VIDEO_ID);
  const frames = sample("suzume.tsv")
    .trim()
    .split(/\r?\n/)
    .slice(1)
    .filter((row) => row.includes("\t"))
    .map((row) => row.split("\t")[0]);
  assert.deepEqual(
    sentences.flatMap((row) => row.split("\t")[0].split(",")),
    frames,
  );
});

test("the snapshot includes the full bilingual guide and phrase readings", () => {
  const rows = guideRows(sample("suzume.jsync"));
  assert.equal(rows.length, 30);
  assert.equal(rows[4].time, 37750);
  assert.equal(rows.flatMap((row) => row.words).length, 151);
  for (const { japanese, english, words } of rows) {
    assert.ok(japanese && english && words.length);
    for (const fields of words) {
      assert.equal(fields.length, 4);
      assert.ok(fields.every((field) => field.trim()));
    }
  }
});
