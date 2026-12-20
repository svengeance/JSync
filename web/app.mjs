import init, {
  captions,
  observe,
  practice_lesson,
  source_state,
  set_sentences,
  suzume_lesson,
  version,
} from "./jsync.js";
import { readGuideFile, savedGuide, rememberGuide } from "./guide.mjs";
import { fetchSuzumeGuide } from "./suzume.mjs";
import { downloadGuide, renderGuide } from "./reading.mjs";
import { DURATION_MS } from "./youtube.mjs";
import { authorize, finishLogin, follow } from "./spotify.mjs";

const el = (id) => document.getElementById(id);
const dialog = el("sources"),
  samples = el("samples"),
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
let studying = false;
function showError(reason) {
  samples.close();
  reading.close();
  status.textContent = reason;
  if (!dialog.open) dialog.showModal();
}
function detach() {
  generation++;
  stop?.();
  stop = undefined;
  source = "preview";
  el("guide-drop").hidden = !studying;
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
function showSamples() {
  dialog.close();
  samples.showModal();
}
el("browse-samples").onclick = showSamples;
el("close-samples").onclick = () => samples.close();
el("practice").onclick = () => {
  samples.close();
  practice_lesson();
};
el("detach").onclick = () => {
  detach();
  dialog.close();
};
let privateLines = "";
let builtIn = "";
let guideRequest = 0;
let pending;
const reading = el("reading");
const list = el("sentences-list");

function getGuide() {
  if (privateLines || builtIn) return Promise.resolve(privateLines || builtIn);
  if (!pending) {
    pending = fetchSuzumeGuide()
      .then((text) => {
        set_sentences(text, false);
        builtIn = text;
        return text;
      })
      .finally(() => {
        pending = undefined;
      });
  }
  return pending;
}

async function syncGuide() {
  const attempt = ++guideRequest;
  drop.hidden = false;
  el("guide-state").textContent = "Loading lyrics and translations…";
  try {
    const text = await getGuide();
    if (
      attempt !== guideRequest ||
      !studying ||
      (privateLines && text !== privateLines)
    )
      return;
    set_sentences(text, true);
    delete el("guide-state").dataset.failed;
    el("guide-state").textContent = "Lyrics & translations";
  } catch {
    if (attempt !== guideRequest || !studying || privateLines) return;
    el("guide-state").dataset.failed = "true";
    el("guide-state").textContent = "Lyrics unavailable. Open guide to retry.";
  }
}

async function readAll() {
  if (!reading.open) {
    reading.showModal();
    reading.scrollTop = 0;
  }
  el("watch-reading").textContent =
    source === "youtube" ? "Back to video" : "Watch with guide";
  el("reading-status").textContent = "Loading lyrics and translations…";
  el("download-guide").disabled = true;
  el("retry-guide").hidden = true;
  try {
    const text = await getGuide();
    if (!reading.open) return;
    renderGuide(list, text);
    el("reading-status").textContent =
      "Select a line for kana, rōmaji and phrase meanings.";
    el("download-guide").disabled = false;
    if (studying && el("guide-state").dataset.failed) syncGuide();
  } catch {
    if (!reading.open) return;
    el("reading-status").textContent =
      "The Japanese lyric source couldn’t load. Retry or open a saved .jsync guide in Samples.";
    el("retry-guide").hidden = false;
  }
}

el("read-guide").onclick =
  el("show-guide").onclick =
  el("retry-guide").onclick =
    readAll;
el("close-reading").onclick = () => reading.close();
reading.onclose = () => list.replaceChildren();
el("download-guide").onclick = () => downloadGuide(privateLines || builtIn);
el("watch-reading").onclick = () => {
  reading.close();
  samples.close();
  if (source !== "youtube") openSample(true);
};

function describeLines(saved) {
  el("guide-summary").textContent = privateLines
    ? "Your guide is ready. Switch between Lines and Notes without losing your place."
    : "Read the whole song or follow the video line by line. Each phrase includes kana, rōmaji and an English meaning.";
  el("pick-lines").textContent = privateLines
    ? "Replace guide"
    : "Upload guide";
  el("forget").hidden = !privateLines;
  if (studying && privateLines)
    el("guide-state").textContent = "Lyrics & translations";
  el("line-status").textContent = privateLines
    ? saved
      ? "Full sentences saved in this browser."
      : "Full sentences loaded for this visit."
    : "Your file stays on this device.";
}
function loadLines(text) {
  if (!text.trim()) throw new Error("This sentence file is empty.");
  set_sentences(text, true);
  privateLines = text;
}
function restoreLines() {
  if (privateLines) return;
  try {
    const local = el("preload");
    const data = local ? local.textContent : savedGuide(localStorage);
    local?.remove();
    if (!data) return;
    set_sentences(data, false);
    privateLines = data;
    el("remember").checked = !local;
    describeLines(!local);
  } catch {
    privateLines = "";
    describeLines(false);
    el("line-status").textContent =
      "Could not restore saved sentences. Open a .jsync file for this visit.";
  }
}
function pickLines() {
  el("sentences").click();
}
el("pick-lines").onclick = pickLines;
el("sentences").onchange = (event) => {
  const file = event.target.files[0];
  event.target.value = "";
  if (file) readGuide(file);
};
const drop = el("guide-drop");
drop.ondragover = (event) => {
  event.preventDefault();
  drop.classList.add("over");
};
drop.ondragleave = () => drop.classList.remove("over");
drop.ondrop = (event) => {
  event.preventDefault();
  drop.classList.remove("over");
  const files = event.dataTransfer.files;
  if (files.length !== 1) return showError("Choose one .jsync guide.");
  readGuide(files[0]);
};
async function readGuide(file) {
  const attempt = generation;
  try {
    const data = await readGuideFile(file);
    if (attempt !== generation) return;
    importLines(data);
  } catch (error) {
    showError(String(error));
  }
}
function importLines(data) {
  loadLines(data);
  if (source === "media" || source === "spotify") detach();
  if (!studying && source === "preview") openSample(true);
  el("sentence-text").value = "";
  if (!savePreference()) return;
  samples.close();
  dialog.close();
}
el("remember").onchange = () => {
  if (privateLines) savePreference();
};
function savePreference() {
  let saved = false;
  try {
    if (el("remember").checked) {
      rememberGuide(localStorage, privateLines);
      saved = true;
    } else {
      rememberGuide(localStorage, "");
    }
  } catch {
    describeLines(false);
    showError(
      "Sentences loaded, but this browser could not update saved data.",
    );
    return false;
  }
  describeLines(saved);
  return true;
}
el("use-lines").onclick = () => {
  try {
    importLines(el("sentence-text").value);
  } catch (error) {
    showError(String(error));
  }
};
el("forget").onclick = () => {
  privateLines = "";
  set_sentences("", true);
  el("remember").checked = false;
  try {
    rememberGuide(localStorage, "");
    describeLines(false);
    if (studying) syncGuide();
  } catch {
    showError(
      "Cleared from this page. Check site storage to clear any saved copy.",
    );
  }
};
function openSample(withPlayer) {
  detach();
  studying = true;
  suzume_lesson();
  restoreLines();
  syncGuide();
  samples.close();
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
    if (lang === "jp") guideRequest++;
    captions(lang === "en", "Pasted captions.lrc", el("paste").value);
    el("paste").value = "";
    dialog.close();
  };
}
el("media").onchange = (e) => {
  const file = e.target.files[0];
  if (!file) return;
  e.target.value = "";
  studying = false;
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
    if (!en) guideRequest++;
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
      else {
        restoreLines();
        if (query.get("guide") === "suzume") readAll();
        else if (!query.has("sample") || query.get("playlist") === "samples")
          showSamples();
      }
    });
    return;
  }
  if (name === "preview") {
    studying = false;
    detach();
    return;
  }
  if (name === "lines") {
    readAll();
    return;
  }
  if (name === "samples") {
    showSamples();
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
