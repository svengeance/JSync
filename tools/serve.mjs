// Loopback only, with no request logging (the OAuth redirect can include a code).
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";

const files = new Map([
  ["icon.svg", "image/svg+xml"],
  ["LICENSE.txt", "text/plain; charset=utf-8"],
  ["index.html", "text/html; charset=utf-8"],
  ["OFL.txt", "text/plain; charset=utf-8"],
  ["FiraSans-OFL.txt", "text/plain; charset=utf-8"],
  ["reading.mjs", "text/javascript"],
  ["suzume.mjs", "text/javascript"],
  ["suzume-guide.json", "application/json"],
  ["guide.mjs", "text/javascript"],
  ["app.mjs", "text/javascript"],
  ["youtube.html", "text/html; charset=utf-8"],
  ["youtube.mjs", "text/javascript"],
  ["spotify.mjs", "text/javascript"],
  ["jsync.js", "text/javascript"],
  ["jsync_bg.wasm", "application/wasm"],
]);
const port = Number(process.argv[2] || 8765);
// Optional private preview. The lesson never enters dist/ or a URL.
const lessonPath = process.argv[3];
let preload = "";
if (lessonPath) {
  if (!lessonPath.toLowerCase().endsWith(".jsync"))
    throw new Error("Expected a .jsync file");
  const text = await readFile(lessonPath, "utf8");
  if (!text.replace(/^\uFEFF/, "").startsWith("JSync/1\t"))
    throw new Error("Invalid lesson header");
  preload =
    '<div hidden id="preload">' +
    text.replaceAll("&", "&amp;").replaceAll("<", "&lt;") +
    "</div>";
}
createServer(async (req, res) => {
  if (preload && req.headers.host !== "127.0.0.1:" + port) {
    res.writeHead(403).end();
    return;
  }
  const name = req.url.split("?")[0].slice(1) || "index.html";
  if (!files.has(name) || !["HEAD", "GET"].includes(req.method)) {
    res.writeHead(404).end();
    return;
  }
  try {
    let body = await readFile(new URL("../dist/web/" + name, import.meta.url));
    if (preload && name === "index.html") {
      body = body.toString().replace("<body>", () => "<body>" + preload);
    }
    res
      .writeHead(200, {
        "Cross-Origin-Resource-Policy": "same-origin",
        "Content-Type": files.get(name),
        "Cache-Control": "no-store",
        "X-Content-Type-Options": "nosniff",
        "Referrer-Policy":
          name === "youtube.html" ? "strict-origin" : "no-referrer",
        "X-Frame-Options": name === "youtube.html" ? "SAMEORIGIN" : "DENY",
      })
      .end(body);
  } catch {
    res.writeHead(404).end("Build the web package first.");
  }
}).listen(port, "127.0.0.1", () =>
  console.log(
    "JSync at http://127.0.0.1:" + port + (preload ? "/?sample=suzume" : "/"),
  ),
);
