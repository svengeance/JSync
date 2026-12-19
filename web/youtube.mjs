// The player frame loads the YouTube API on demand. It posts only clock
// updates and player availability to the reader.
export const VIDEO_ID = "Xs0Lxif1u9E";
export const DURATION_MS = 236380;

export function readClock(player) {
  const state = player.getPlayerState();
  const length = Math.round(player.getDuration() * 1000);
  const seconds = player.getCurrentTime();
  const rate = player.getPlaybackRate();
  // Metadata can be unavailable until the first playback request.
  if (!Number.isFinite(length)) return null;
  if (length === 0 || state === -1 || state === 5) {
    return { position: 0, length: DURATION_MS, rate: 0 };
  }
  const id = player.getVideoData?.()?.video_id;
  if ((id && id !== VIDEO_ID) || Math.abs(length - DURATION_MS) > 900)
    return null;
  if (!Number.isFinite(seconds) || !Number.isFinite(rate)) return null;
  return {
    position:
      state === 0
        ? length
        : Math.round(Math.max(0, Math.min(length, seconds * 1000))),
    length,
    rate: state === 1 && rate > 0 ? rate : 0,
  };
}

function initialize() {
  const send = (data) => window.parent.postMessage(data, location.origin);
  const frame = document.getElementById("official");
  const video = new URL("https://www.youtube-nocookie.com/embed/" + VIDEO_ID);
  video.search = new URLSearchParams({
    origin: location.origin,
    enablejsapi: "1",
    playsinline: "1",
    autoplay: "0",
    rel: "0",
  });
  let timer, player, last;
  function update() {
    clearTimeout(timer);
    if (!player) return;
    const clock = readClock(player);
    if (!clock) {
      send({ type: "unavailable" });
      return;
    }
    if (
      clock.position !== last?.position ||
      clock.rate !== last?.rate ||
      clock.length !== last?.length
    ) {
      send({ type: "clock", ...clock });
      last = clock;
    }
    // Re-anchor while playing. Check paused seeks less often.
    if (!document.hidden && [1, 2, 3].includes(player.getPlayerState())) {
      timer = setTimeout(update, clock.rate ? 250 : 800);
    }
  }
  function unavailable() {
    clearTimeout(timer);
    send({ type: "unavailable" });
  }
  document.addEventListener("visibilitychange", update);
  window.onYouTubeIframeAPIReady = () => {
    frame.src = video.href;
    new window.YT.Player(frame, {
      events: {
        onReady(event) {
          player = event.target;
          update();
        },
        onStateChange: update,
        onPlaybackRateChange: update,
        onError: unavailable,
      },
    });
  };
  const api = document.createElement("script");
  api.src = "https://www.youtube.com/iframe_api";
  api.onerror = unavailable;
  document.head.append(api);
}

if (typeof document !== "undefined" && document.getElementById("official"))
  initialize();
