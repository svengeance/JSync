import init, {
  captions,
  observe,
  source_state,
  suzume_lesson,
  version,
} from "./jsync.js";
import { DURATION_MS } from "./youtube.mjs";
import { authorize, finishLogin, follow } from "./spotify.mjs";

const el = (id) => document.getElementById(id);
const dialog = el("sources"),
  video = el("video"),
  status = el("status");
const redirect = location.origin + location.pathname;
const query = new URLSearchParams(location.search);
const isCallback = query.has("code") || query.has("error");
if (isCallback) history.replaceState(null, "", location.pathname);
el("redirect").textContent = redirect;
let english = false,
  url,
  stop,
  source = "preview",
  mediaName;
let generation = 0;
function showError(reason) {
  status.textContent = reason;
  if (!dialog.open) dialog.showModal();
}
function detach() {
  generation++;
  stop?.();
  stop = undefined;
  source = "preview";
  if (url) {
    video.pause();
    video.removeAttribute("src");
    video.load();
    video.hidden = true;
    URL.revokeObjectURL(url);
    url = undefined;
  }
  el("track").hidden = el("detach").hidden = true;
  el("track").removeAttribute("href");
  el("login").hidden = false;
  status.textContent = "Silent preview";
  source_state("");
}
el("close").onclick = () => dialog.close();
el("detach").onclick = () => {
  detach();
  dialog.close();
};
function openSample(withPlayer) {
  detach();
  suzume_lesson();
  dialog.close();
  const name = "Suzume · RADWIMPS feat. Toaka";
  status.textContent = name + " · Silent preview";
  if (!withPlayer) return;

  const host = el("youtube");
  const frame = document.createElement("iframe");
  frame.src = "./youtube.html";
  frame.title = name + " · Official lyric video";
  frame.allow = "fullscreen; picture-in-picture; encrypted-media";
  frame.referrerPolicy = "strict-origin";
  source = "youtube";
  host.hidden = el("detach").hidden = false;
  status.textContent = "Connecting to YouTube…";
  observe("youtube", name, 0, DURATION_MS, 0, true);

  function unavailable() {
    detach();
    showError(
      "The YouTube player is unavailable. Close this menu to study silently, or retry the official lyric video.",
    );
  }
  let connected = false;
  function onClock(event) {
    if (
      event.origin !== location.origin ||
      event.source !== frame.contentWindow ||
      source !== "youtube"
    )
      return;
    const data = event.data;
    if (data?.type === "unavailable") return unavailable();
    if (data?.type !== "clock") return;
    const { position, length, rate } = data;
    if (
      ![position, length, rate].every(Number.isFinite) ||
      Math.abs(length - DURATION_MS) > 900 ||
      position < 0 ||
      position > length ||
      rate < 0
    )
      return;
    if (!connected) {
      connected = true;
      clearTimeout(timeout);
      status.textContent = name + " · YouTube";
    }
    observe("youtube", name, position, length, rate, true);
  }

  const timeout = setTimeout(unavailable, 20000);
  stop = () => {
    clearTimeout(timeout);
    window.removeEventListener("message", onClock);
    frame.remove();
    host.hidden = true;
  };
  window.addEventListener("message", onClock);
  host.append(frame);
}
el("watch").onclick = () => openSample(true);
el("study").onclick = () => openSample(false);
el("pick").onclick = () => el("media").click();
function openCaptions(en) {
  if (dialog.open) dialog.close();
  english = en;
  el("file").click();
}
for (const lang of ["jp", "en"]) {
  el("open-" + lang).onclick = () => openCaptions(lang === "en");
  el("paste-" + lang).onclick = () => {
    if (!el("paste").value.trim()) {
      el("paste").focus();
      return;
    }
    captions(lang === "en", "Pasted captions.lrc", el("paste").value);
    el("paste").value = "";
    dialog.close();
  };
}
el("media").onchange = (e) => {
  const file = e.target.files[0];
  if (!file) return;
  e.target.value = "";
  detach();
  source = "media";
  mediaName = file.name;
  url = URL.createObjectURL(file);
  video.src = url;
  video.className = file.type.startsWith("audio") ? "audio" : "";
  video.hidden = el("detach").hidden = false;
  status.textContent = file.name;
  dialog.close();
};
function mediaTime() {
  if (source !== "media" || !Number.isFinite(video.duration)) return;
  observe(
    "file",
    mediaName,
    video.currentTime * 1000,
    video.duration * 1000,
    video.paused || video.seeking || video.ended || video.readyState < 3
      ? 0
      : video.playbackRate,
    true,
  );
}
for (const event of [
  "loadedmetadata",
  "playing",
  "pause",
  "waiting",
  "ended",
  "seeking",
  "seeked",
  "ratechange",
  "timeupdate",
]) {
  video.addEventListener(event, mediaTime);
}
video.onerror = () => {
  if (source !== "media") return;
  detach();
  showError(
    "The browser could not open this media file. Try a supported video or audio format.",
  );
};
el("file").onchange = async (e) => {
  const file = e.target.files[0],
    en = english;
  if (!file) return;
  e.target.value = "";
  if (file.size > 4194304)
    return showError("Select a subtitle file under 4 MB.");
  try {
    const data = new TextDecoder("utf-8", { fatal: true }).decode(
      await file.arrayBuffer(),
    );
    captions(en, file.name, data);
    if (dialog.open) dialog.close();
  } catch {
    showError("Could not load this subtitle file. Use UTF-8 text.");
  }
};

el("login").onsubmit = async (e) => {
  e.preventDefault();
  try {
    location.assign(
      await authorize(el("client").value.trim(), redirect, sessionStorage),
    );
  } catch (error) {
    showError(error.message);
  }
};

async function login() {
  if (!isCallback) return;
  const attempt = generation;
  try {
    const tokens = await finishLogin(query, redirect, sessionStorage);
    if (attempt !== generation) return;
    source = "spotify";
    el("login").hidden = true;
    el("detach").hidden = false;
    source_state("Checking Spotify…");
    stop = follow(tokens, (result) => {
      el("track").hidden = !result.id;
      if (result.error) {
        status.textContent = result.error;
        source_state(result.error);
        return;
      }
      el("track").href =
        "https://open.spotify.com/track/" + encodeURIComponent(result.id);
      status.textContent = result.name;
      observe(
        result.id,
        result.name,
        result.position,
        result.length,
        result.rate,
        false,
      );
    });
  } catch (error) {
    if (attempt === generation) showError(error.message);
  }
}

window.jsyncAction = (name) => {
  if (name === "ready") {
    queueMicrotask(() => {
      el("version").textContent = "v" + version();
      if (isCallback) login();
      else if (query.get("sample") === "suzume")
        openSample(!query.has("silent"));
    });
    return;
  }
  if (name === "preview") {
    detach();
    return;
  }
  if (name === "sources") {
    dialog.showModal();
    return;
  }
  openCaptions(name === "english");
};
try {
  await init();
} catch (error) {
  if (el("iced"))
    el("iced").textContent =
      "Unable to load the reader. Check WebAssembly support and refresh.";
  console.error(error);
}
