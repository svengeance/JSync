// File objects come from the picker or from a drop. Never send them to a server.
export async function readGuideFile(file) {
  if (file.size > 256 * 1024)
    throw new Error("Choose a .jsync file up to 256 KiB.");
  const data = new TextDecoder("utf-8", { fatal: true }).decode(
    await file.arrayBuffer(),
  );
  if (!data.trim()) throw new Error("This guide is empty.");
  return data;
}

const key = "jsync.suzume.sentences.v1";

export function savedGuide(storage) {
  return storage.getItem(key);
}

export function rememberGuide(storage, text) {
  if (text) storage.setItem(key, text);
  else storage.removeItem(key);
}
