// Build the same static bundle locally and on Pages. Only copy public assets.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

process.chdir(fileURLToPath(new URL("../", import.meta.url)));
const target = "wasm32-unknown-unknown";
const cli = process.env.WASM_BINDGEN || "wasm-bindgen";
const expected = readFileSync("Cargo.lock", "utf8").match(
  /name = "wasm-bindgen"\s+version = "([^"]+)"/,
)?.[1];
const installed = execFileSync(cli, ["--version"], { encoding: "utf8" }).trim();
if (!expected || installed !== "wasm-bindgen " + expected) {
  throw new Error("Expected wasm-bindgen " + expected + ". Found " + installed);
}
const { target_directory: dir } = JSON.parse(
  execFileSync(
    "cargo",
    ["metadata", "--locked", "--no-deps", "--format-version", "1"],
    { encoding: "utf8" },
  ),
);
execFileSync(
  "cargo",
  ["build", "--locked", "--profile", "web", "--target", target],
  { stdio: "inherit" },
);
const out = "dist/web";
mkdirSync(out, { recursive: true });
execFileSync(
  cli,
  [
    "--no-typescript",
    "--remove-name-section",
    "--target",
    "web",
    "--out-dir",
    out,
    join(dir, target, "web", "jsync.wasm"),
  ],
  { stdio: "inherit" },
);
for (const file of [
  "index.html",
  "icon.svg",
  "app.mjs",
  "guide.mjs",
  "suzume.mjs",
  "reading.mjs",
  "spotify.mjs",
  "youtube.html",
  "youtube.mjs",
]) {
  copyFileSync(join("web", file), join(out, file));
}
for (const file of ["OFL.txt", "FiraSans-OFL.txt"]) {
  copyFileSync(join("assets", file), join(out, file));
}
copyFileSync("samples/suzume-guide.json", join(out, "suzume-guide.json"));
copyFileSync("LICENSE", join(out, "LICENSE.txt"));
