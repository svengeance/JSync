// Only the short-lived PKCE transaction survives a redirect. OAuth tokens stay in memory.
const ACCOUNTS = "https://accounts.spotify.com";
const PLAYER = "https://api.spotify.com/v1/me/player/currently-playing";
const SCOPE = "user-read-currently-playing";
const KEY = "jsync.pkce.v1";
const encode = (bytes) =>
  btoa(String.fromCharCode(...bytes))
    .replaceAll("+", "-")
    .replaceAll("/", "_")
    .replace(/=+$/, "");
const random = () => encode(crypto.getRandomValues(new Uint8Array(32)));

export async function authorize(client, redirect, storage) {
  const url = new URL(redirect);
  if (
    url.protocol !== "https:" &&
    !(url.protocol === "http:" && ["127.0.0.1", "[::1]"].includes(url.hostname))
  ) {
    throw new Error("Use HTTPS or the registered 127.0.0.1 loopback address.");
  }
  if (!/^[a-z0-9]{32}$/i.test(client))
    throw new Error("Enter the public Client ID from your Spotify app.");
  const verifier = random();
  const state = random();
  const hash = await crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(verifier),
  );
  const args = new URLSearchParams({
    client_id: client,
    response_type: "code",
    redirect_uri: redirect,
    scope: SCOPE,
    code_challenge_method: "S256",
    code_challenge: encode(new Uint8Array(hash)),
    state,
  });
  storage.setItem(
    KEY,
    JSON.stringify({ verifier, state, client, redirect, created: Date.now() }),
  );
  return ACCOUNTS + "/authorize?" + args;
}

export async function finishLogin(query, redirect, storage, request = fetch) {
  const raw = storage.getItem(KEY);
  storage.removeItem(KEY);
  const pending = raw && JSON.parse(raw);
  if (
    !pending ||
    !pending.state ||
    pending.redirect !== redirect ||
    pending.state !== query.get("state") ||
    Date.now() - pending.created > 600000
  ) {
    throw new Error(
      "Sign-in expired or could not be verified. Please reconnect.",
    );
  }
  if (query.has("error") || !query.get("code"))
    throw new Error("Spotify authorization was cancelled.");
  return exchange(
    pending.client,
    {
      grant_type: "authorization_code",
      redirect_uri: redirect,
      code: query.get("code"),
      code_verifier: pending.verifier,
    },
    request,
  );
}

async function exchange(client, fields, request) {
  const response = await request(ACCOUNTS + "/api/token", {
    method: "POST",
    redirect: "error",
    credentials: "omit",
    body: new URLSearchParams({ client_id: client, ...fields }),
    signal: AbortSignal.timeout(12000),
  });
  if (!response.ok)
    throw new Error(
      "Spotify sign-in failed. Check the redirect URI and reconnect.",
    );
  const body = await response.json();
  if (!body.access_token || !Number.isFinite(body.expires_in))
    throw new Error("Invalid sign-in response.");
  return {
    client,
    access: body.access_token,
    refresh: body.refresh_token || fields.refresh_token,
    expires: Date.now() + body.expires_in * 1000,
  };
}

export async function sample(auth, request = fetch, retry = true) {
  if (auth.expires < Date.now() + 30000) {
    if (!auth.refresh)
      return { error: "Session expired. Reconnect to Spotify." };
    try {
      Object.assign(
        auth,
        await exchange(
          auth.client,
          {
            grant_type: "refresh_token",
            refresh_token: auth.refresh,
          },
          request,
        ),
      );
    } catch {
      return { error: "Session refresh failed. Reconnect to Spotify." };
    }
  }
  const start = performance.now();
  const response = await request(PLAYER, {
    headers: { Authorization: "Bearer " + auth.access },
    cache: "no-store",
    redirect: "error",
    credentials: "omit",
    signal: AbortSignal.timeout(10000),
  });
  if (response.status === 401 && retry) {
    auth.expires = 0;
    return sample(auth, request, false);
  }
  if (response.status === 429) {
    const seconds = Math.max(
      1,
      Number(response.headers.get("Retry-After")) || 60,
    );
    const body = await response.json().catch(() => ({}));
    const quota = (body.error?.reason ?? body.reason) === "QUOTA_EXCEEDED";
    return {
      error: quota
        ? "Spotify quota reached. Reconnect later."
        : "Spotify rate limit. Waiting to retry.",
      retryAfter: seconds,
      delay: quota ? null : seconds * 1000,
    };
  }
  if (response.status === 204)
    return { error: "No active Spotify device", delay: 10000 };
  if (response.status === 403)
    return { error: "Spotify denied access. Check the app and allowed users." };
  if (response.status === 401)
    return { error: "Sign-in expired. Reconnect to Spotify." };
  if (!response.ok) return { error: "Spotify unavailable", delay: 15000 };
  const body = await response.json();
  const item = body.item;
  if (
    !item?.id ||
    item.type !== "track" ||
    !Number.isFinite(body.progress_ms) ||
    !Number.isFinite(item.duration_ms) ||
    item.duration_ms <= 0
  ) {
    return { error: "Waiting for a timed Spotify track", delay: 8000 };
  }
  const playing = body.is_playing === true;
  // timestamp marks a state change. progress_ms is already the current position.
  const transport = playing
    ? Math.min(500, (performance.now() - start) / 2)
    : 0;
  const position = Math.min(
    item.duration_ms,
    Math.max(0, body.progress_ms + transport),
  );
  const artists = (item.artists || []).map((a) => a.name).join(", ");
  return {
    id: item.id,
    name: [item.name, artists].filter(Boolean).join("  /  "),
    position,
    length: item.duration_ms,
    rate: playing ? 1 : 0,
    delay: playing
      ? Math.min(4000, Math.max(1500, item.duration_ms - position + 300))
      : 8000,
  };
}

// At most one request per session in flight. A stale response cannot replace a new source.
export function follow(auth, send, page = document, request = fetch) {
  let timer,
    stopped = false,
    busy = false,
    blockedUntil = 0,
    terminal = false;
  async function poll() {
    clearTimeout(timer);
    if (stopped || busy || terminal || page.hidden) return;
    if (Date.now() < blockedUntil) {
      timer = setTimeout(poll, Math.min(2147483647, blockedUntil - Date.now()));
      return;
    }
    busy = true;
    let result;
    try {
      result = await sample(auth, request);
    } catch {
      result = { error: "Connection lost. Retrying Spotify.", delay: 15000 };
    }
    busy = false;
    if (stopped) return;
    if (result.retryAfter) blockedUntil = Date.now() + 1000 * result.retryAfter;
    terminal = !result.delay;
    send(result);
    if (!terminal && !page.hidden)
      timer = setTimeout(poll, Math.min(2147483647, result.delay));
  }
  page.addEventListener("visibilitychange", poll);
  poll();
  return () => {
    stopped = true;
    clearTimeout(timer);
    page.removeEventListener("visibilitychange", poll);
  };
}
