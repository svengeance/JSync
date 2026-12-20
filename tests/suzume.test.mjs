import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { assembleGuide, fetchSuzumeGuide, guideRows } from "../web/suzume.mjs";

const notes = {
  record: 123,
  vocabulary: {
    海は: ["うみは", "umi wa", "sea"],
    青い: ["あおい", "aoi", "blue"],
  },
  translations: [
    {
      frames: "906,1053",
      sourceLines: 2,
      english: "The sea is blue.",
      phraseLengths: [2, 2],
    },
  ],
};
const record = {
  id: 123,
  artistName: "RADWIMPS",
  duration: 236.39,
  syncedLyrics: "[00:04.12] 海 は\r\n[00:06.00]\r\n[00:07.40] 青い",
};

test("an automatic guide pairs the requested text with video frames and readings", async () => {
  const requests = [];
  const text = await fetchSuzumeGuide(async (url, options) => {
    requests.push(String(url));
    assert.equal(options.credentials, "omit");
    assert.equal(options.referrerPolicy, "no-referrer");
    return Response.json(requests.length === 1 ? notes : record);
  });
  assert.equal(requests.length, 2);
  assert.equal(requests[1], "https://lrclib.net/api/get/123");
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
test("changed text and different recordings cannot silently misalign a guide", () => {
  for (const change of [
    { id: 99 },
    { duration: 124 },
    { syncedLyrics: null },
    { syncedLyrics: "[00:03]空は\n[00:06]青い" },
    { syncedLyrics: record.syncedLyrics + "\n[00:20]海" },
  ]) {
    assert.throws(() => assembleGuide(notes, { ...record, ...change }));
  }
});
test("an unavailable lyric source is reported instead of showing an empty guide", async () => {
  let first = true;
  await assert.rejects(
    fetchSuzumeGuide(async () => {
      if (!first) return new Response(null, { status: 503 });
      first = false;
      return Response.json(notes);
    }),
    /Japanese lyrics/,
  );
});
test("the published translation guide covers every study screen in video order", () => {
  const load = (name) =>
    readFileSync(new URL("../samples/" + name, import.meta.url), "utf8");
  const data = JSON.parse(load("suzume-guide.json"));
  const frames = load("suzume.tsv")
    .trim()
    .split(/\r?\n/)
    .slice(1)
    .filter((row) => row.includes("\t"))
    .map((row) => row.split("\t")[0]);
  assert.deepEqual(
    data.translations.flatMap((line) => line.frames.split(",")),
    frames,
  );
  assert.equal(
    data.translations.reduce((n, line) => n + line.sourceLines, 0),
    33,
  );
  assert.ok(
    data.translations.every(
      (line) => line.english && line.phraseLengths.every((size) => size > 0),
    ),
  );
});
