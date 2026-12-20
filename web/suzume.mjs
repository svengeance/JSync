// Both the bundled and imported guides use the Rust sentence format.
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
