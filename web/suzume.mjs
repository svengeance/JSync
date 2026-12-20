import { VIDEO_ID, DURATION_MS } from "./youtube.mjs";

const differentEdition =
  "The lyric source no longer matches this edition of Suzume.";

export function assembleGuide(notes, record) {
  if (
    record.id !== notes.record ||
    record.artistName !== "RADWIMPS" ||
    !Number.isFinite(record.duration) ||
    Math.abs(record.duration * 1000 - DURATION_MS) > 900 ||
    typeof record.syncedLyrics !== "string"
  )
    throw new Error(differentEdition);

  // The recording groups several video screens into a single LRC line and
  // vice versa. The guide keeps the video frames as its only time base.
  const source = record.syncedLyrics
    .split(/\r?\n/)
    .map((row) => row.replace(/^\[\d+:\d+(?:\.\d+)?\]/, "").replace(/\s/g, ""))
    .filter(Boolean);
  const rows = ["JSync/1\t" + VIDEO_ID];
  let index = 0;
  for (const {
    frames,
    sourceLines,
    english,
    phraseLengths,
    glosses,
  } of notes.translations) {
    // The synchronized single omits a kana in the video spelling.
    const line = source
      .slice(index, index + sourceLines)
      .join("")
      .replace("届る", "届ける");
    index += sourceLines;
    const chars = Array.from(line);
    const parts = [];
    let cursor = 0;
    if (phraseLengths.length === 0) {
      if (!/^[ル・]+$/u.test(line)) throw new Error(differentEdition);
      parts.push([line, "る", "ru", "repeated sound"].join("|"));
      cursor = chars.length;
    }
    for (const [i, length] of phraseLengths.entries()) {
      const word = chars.slice(cursor, cursor + length).join("");
      cursor += length;
      if (!Object.hasOwn(notes.vocabulary, word))
        throw new Error(differentEdition);
      const [kana, romaji, gloss] = notes.vocabulary[word];
      parts.push([word, kana, romaji, glosses?.[i] ?? gloss].join("|"));
    }
    if (cursor !== chars.length) throw new Error(differentEdition);
    rows.push([frames, english, ...parts].join("\t"));
  }
  if (index !== source.length) throw new Error(differentEdition);
  return rows.join("\n") + "\n";
}

export async function fetchSuzumeGuide(fetcher = fetch) {
  const options = {
    credentials: "omit",
    referrerPolicy: "no-referrer",
    signal: AbortSignal.timeout(12000),
  };
  const notes = await fetcher(
    new URL("./suzume-guide.json", import.meta.url),
    options,
  );
  if (!notes.ok) throw new Error("Could not load the translations.");
  const data = await notes.json();
  const response = await fetcher(
    "https://lrclib.net/api/get/" + data.record,
    options,
  );
  if (!response.ok) throw new Error("Could not load Japanese lyrics.");
  return assembleGuide(data, await response.json());
}

// Convert both imported and built-in guides to rows for the reading view.
// Only call this after the shared Rust parser has accepted the guide.
export function guideRows(text) {
  return text
    .trim()
    .split(/\r?\n/)
    .slice(1)
    .map((line) => {
      const [frames, english, ...parts] = line.split("\t");
      const words = parts.map((part) => part.split("|"));
      return {
        time: Math.ceil((Number(frames.split(",")[0]) * 1000) / 24),
        japanese: words.map((word) => word[0]).join(""),
        english,
        words,
      };
    });
}
