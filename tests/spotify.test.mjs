import { test } from "node:test";
import assert from "node:assert/strict";
import { authorize, finishLogin, sample, follow } from "../web/spotify.mjs";

const client = "a".repeat(32);
const redirect = "http://127.0.0.1:8765/";
const auth = () => ({
  client,
  access: "mock",
  expires: Date.now() + 3600000,
  refresh: "mock-refresh",
});
const song = {
  id: "test",
  type: "track",
  name: "Test",
  artists: [{ name: "Artist" }],
  duration_ms: 236390,
};
const snap = (position, playing) =>
  Response.json({
    progress_ms: position,
    timestamp: 12345,
    is_playing: playing,
    item: song,
  });
function storage() {
  const data = new Map();
  return {
    getItem: (k) => data.get(k),
    setItem: (k, v) => data.set(k, v),
    removeItem: (k) => data.delete(k),
    data,
  };
}

test("PKCE requests only currently-playing and consumes the transaction once", async () => {
  const st = storage();
  const args = new URL(await authorize(client, redirect, st)).searchParams;
  assert.equal(args.get("scope"), "user-read-currently-playing");
  assert.equal(args.get("code_challenge_method"), "S256");
  assert.equal(args.get("redirect_uri"), redirect);
  assert.equal(args.has("client_secret"), false);
  const query = new URLSearchParams({
    code: "example",
    state: args.get("state"),
  });
  const tokens = await finishLogin(
    query,
    redirect,
    st,
    async (url, { body }) => {
      assert.equal(url, "https://accounts.spotify.com/api/token");
      assert.equal(body.has("client_secret"), false);
      assert.equal(body.get("grant_type"), "authorization_code");
      const verifier = new TextEncoder().encode(body.get("code_verifier"));
      const digest = await crypto.subtle.digest("SHA-256", verifier);
      assert.equal(
        Buffer.from(digest).toString("base64url"),
        args.get("code_challenge"),
      );
      return Response.json({ access_token: "mock", expires_in: 3600 });
    },
  );
  assert.equal(tokens.access, "mock");
  assert.equal(st.data.size, 0);
  await assert.rejects(
    finishLogin(query, redirect, st, assert.fail),
    /verified/,
  );
});

test("rejects bad callbacks and non-loopback HTTP before exchanging anything", async () => {
  const st = storage();
  await assert.rejects(authorize(client, "http://example.com/", st), /HTTPS/);
  await authorize(client, redirect, st);
  await assert.rejects(
    finishLogin(
      new URLSearchParams({ code: "example", state: "wrong" }),
      redirect,
      st,
      assert.fail,
    ),
    /verified/,
  );
});

test("reads progress, including pauses and backward seeks, independently of the change timestamp", async () => {
  const result = await sample(auth(), async (url, options) => {
    assert.equal(url, "https://api.spotify.com/v1/me/player/currently-playing");
    assert.equal(options.method ?? "GET", "GET");
    assert.equal(options.headers.Authorization, "Bearer mock");
    return snap(37840, true);
  });
  assert.ok(result.position >= 37840 && result.position <= 38340);
  assert.equal(result.rate, 1);
  const paused = await sample(auth(), async () => snap(980, false));
  assert.equal(paused.position, 980);
  assert.equal(paused.rate, 0);
  assert.equal(paused.name, "Test  /  Artist");
});

test("handles missing data, access denial and retry limits", async () => {
  const run = (res) => sample(auth(), async () => res);
  assert.match(
    (await run(new Response(null, { status: 204 }))).error,
    /device/,
  );
  assert.match(
    (await run(new Response(null, { status: 403 }))).error,
    /denied/,
  );
  assert.match((await run(snap(null, true))).error, /Waiting/);
  const rate = await run(
    Response.json({}, { status: 429, headers: { "Retry-After": "19" } }),
  );
  assert.equal(rate.delay, 19000);
  const quota = await run(
    Response.json({ error: { reason: "QUOTA_EXCEEDED" } }, { status: 429 }),
  );
  assert.equal(quota.delay, null);
});

test("refreshes an expired access token once and retains the refresh token when omitted", async () => {
  const login = auth();
  let n = 0;
  const result = await sample(login, async (url, o) => {
    if (++n === 1) return new Response(null, { status: 401 });
    if (n === 2) {
      assert.equal(o.body.get("grant_type"), "refresh_token");
      assert.equal(o.body.get("refresh_token"), login.refresh);
      return Response.json({ access_token: "fresh", expires_in: 3600 });
    }
    assert.equal(o.headers.Authorization, "Bearer fresh");
    return snap(4200, false);
  });
  assert.equal(result.position, 4200);
  assert.equal(n, 3);
  assert.equal(login.refresh, "mock-refresh");
});

test("a hidden page makes no requests and disconnect ignores in-flight results", async () => {
  const page = new EventTarget();
  page.hidden = true;
  let calls = 0,
    sends = 0;
  const stop = follow(
    auth(),
    () => sends++,
    page,
    async () => {
      calls++;
      return snap(99, false);
    },
  );
  assert.equal(calls, 0);
  page.hidden = false;
  page.dispatchEvent(new Event("visibilitychange"));
  assert.equal(calls, 1);
  stop();
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(sends, 0);
});
