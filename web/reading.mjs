import { guideRows } from "./suzume.mjs";

function node(tag, value, lang) {
  const element = document.createElement(tag);
  element.textContent = value;
  if (lang) element.lang = lang;
  return element;
}

function phrases(words) {
  const parts = document.createElement("div");
  parts.className = "phrases";
  for (const [word, kana, romaji, gloss] of words) {
    const item = document.createElement("div");
    item.append(
      node("small", kana, "ja"),
      node("strong", word, "ja"),
      node("span", romaji),
      node("div", gloss),
    );
    parts.append(item);
  }
  return parts;
}

export function renderGuide(list, text) {
  const fragment = document.createDocumentFragment();
  let previous;
  for (const { time, japanese, english, words } of guideRows(text)) {
    // Consecutive identical vocal cues share one entry in the reading view.
    if (previous?.japanese === japanese && previous.english === english)
      continue;
    previous = { japanese, english };
    const row = document.createElement("details");
    const heading = document.createElement("summary");
    const seconds = Math.floor(time / 1000);
    const stamp =
      Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
    heading.append(
      node("time", stamp),
      node("span", japanese, "ja"),
      node("span", english),
    );
    row.append(heading, phrases(words));
    row.open = time === 37750;
    fragment.append(row);
  }
  list.replaceChildren(fragment);
}

export function downloadGuide(text) {
  const link = document.createElement("a");
  link.download = "Suzume.jsync";
  link.href = URL.createObjectURL(
    new Blob([text], { type: "text/plain;charset=utf-8" }),
  );
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 30000);
}
