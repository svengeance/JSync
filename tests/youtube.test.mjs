import { test } from "node:test";
import assert from "node:assert/strict";
import { DURATION_MS, VIDEO_ID, readClock } from "../web/youtube.mjs";

function player({
  state = 1,
  time = 37.75,
  length = 236.38,
  rate = 1,
  id = VIDEO_ID,
} = {}) {
  return {
    getPlayerState: () => state,
    getDuration: () => length,
    getCurrentTime: () => time,
    getPlaybackRate: () => rate,
    getVideoData: () => ({ video_id: id }),
  };
}

test("the lesson starts paused while YouTube loads metadata", () => {
  for (const state of [-1, 5]) {
    assert.deepEqual(readClock(player({ state, length: 0 })), {
      position: 0,
      length: DURATION_MS,
      rate: 0,
    });
  }
});

test("video time directly selects the first lyric screen at any speed", () => {
  for (const rate of [0.5, 1, 1.5]) {
    assert.deepEqual(readClock(player({ rate })), {
      position: 37750,
      length: DURATION_MS,
      rate,
    });
  }
});

test("a paused seek and buffering freeze at the new position", () => {
  for (const state of [2, 3]) {
    assert.deepEqual(readClock(player({ state, time: 184, rate: 2 })), {
      position: 184000,
      length: DURATION_MS,
      rate: 0,
    });
  }
});

test("an ended video stays stopped at the end, even if the playhead resets", () => {
  assert.deepEqual(readClock(player({ state: 0, time: 0 })), {
    position: DURATION_MS,
    length: DURATION_MS,
    rate: 0,
  });
});

test("a different recording or invalid time cannot drive the lesson", () => {
  assert.equal(readClock(player({ id: "other" })), null);
  assert.equal(readClock(player({ length: 241 })), null);
  assert.equal(readClock(player({ length: NaN })), null);
  assert.equal(readClock(player({ time: NaN })), null);
});
