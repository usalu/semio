/** 🧪 Exercises the Pages service worker with Fetch API responses. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

const origin = "https://gis.example";
const slowOrigin = JSON.parse(readFileSync(new URL("./offline-slow-origin.json", import.meta.url), "utf8"));
const source = readFileSync(new URL("../start/offline.js", import.meta.url), "utf8")
  .replace("new Set([])", 'new Set(["/", "/map/", "/map/index.html", "/assets/model.bin", "/assets/chunk-F8kb7Auv.js", "/engine.bin", "/manifest.json"])');

function worker(fetch, timers = { setTimeout, clearTimeout }) {
  const handlers = new Map();
  const stored = new Map([[slowOrigin.path, new Response(slowOrigin.cached)], ["/assets/model.bin", new Response("Saved model")], ["/assets/chunk-F8kb7Auv.js", new Response("Saved chunk")], ["/assets/chunk-Oldx1234.js", new Response("Previous bundle")]]);
  const cache = {
    match: (path) => stored.get(path)?.clone(),
    keys: async () => [...stored.keys()].map((path) => new Request(new URL(path, origin))),
    delete: async (request) => stored.delete(new URL(request.url).pathname),
    put: async (path, response) => { stored.set(path, response); },
  };
  runInNewContext(source, {
    addEventListener: (name, handler) => handlers.set(name, handler),
    caches: { open: async () => cache },
    clients: { claim: async () => undefined },
    fetch,
    location: { origin },
    Response,
    URL,
    ...timers,
  });
  const dispatch = async (path, options, waitForLifetime = true) => {
    let response;
    const pending = [];
    handlers.get("fetch")({
      request: new Request(new URL(path, origin), options),
      respondWith: (value) => { response = value; },
      waitUntil: (value) => pending.push(value),
    });
    const result = await response;
    if (waitForLifetime) await Promise.all(pending);
    return result;
  };
  dispatch.activate = () => new Promise((resolve) => {
    handlers.get("activate")({ waitUntil: (promise) => resolve(promise) });
  });
  dispatch.warm = (loaded) => new Promise((resolve) => {
    handlers.get("message")({ data: { loaded }, waitUntil: (promise) => resolve(promise) });
  });
  return dispatch;
}

test("unavailable origin serves the visited map at either canonical spelling", async () => {
  const request = worker(async () => { throw new Error("offline"); });
  for (const path of ["/map", "/map/", "/map/index.html"]) {
    assert.equal(await (await request(path)).text(), "Saved map");
    assert.equal(await (await request(path, { method: "HEAD" })).text(), "");
  }
});

test("the GIS descriptor probe can bypass the HTTP cache and still recover offline", async () => {
  const request = worker(async () => { throw new Error("offline"); });
  const result = await request("/assets/model.bin", { method: "HEAD", cache: "no-store" });
  assert.equal(result.status, 200);
  assert.equal(await result.text(), "");
});

test("temporary origin failure preserves cached runtime files", async () => {
  const request = worker(async () => new Response("Unavailable", { status: 503 }));
  const result = await request("/assets/model.bin");
  assert.equal(result.status, 200);
  assert.equal(await result.text(), "Saved model");
  assert.equal((await request("/unknown")).status, 503);
});

test("malformed and cross-origin URLs do not break request handling", async () => {
  const request = worker(async () => { throw new Error("offline"); });
  assert.equal((await request("/%")).status, 404);
  assert.equal(await request("https://tiles.example/"), undefined);
});

test("live response and deliberate 404 take priority over an old cached copy", async () => {
  const request = worker(async ({ url }) => url.endsWith("model.bin")
    ? new Response("Gone", { status: 404 })
    : new Response("Updated map"));
  assert.equal(await (await request("/map/")).text(), "Updated map");
  assert.equal((await request("/assets/model.bin")).status, 404);
});

test("reuses content-addressed bundles and respects explicit reloads", async () => {
  let requests = 0;
  const request = worker(async () => {
    requests += 1;
    return new Response("Network chunk");
  });
  const path = "/assets/chunk-F8kb7Auv.js";
  assert.equal(await (await request(path)).text(), "Saved chunk");
  assert.equal(await (await request(path, { method: "HEAD" })).text(), "");
  assert.equal(requests, 0);
  assert.equal(await (await request(path, { cache: "reload" })).text(), "Network chunk");
  assert.equal(requests, 1);
});

test("warms metadata without waiting for the engine download and coalesces overlapping warmups", async () => {
  let completeEngine;
  const engine = new Promise((resolve) => { completeEngine = resolve; });
  const called = [];
  const request = worker(async (path) => {
    called.push(path);
    if (path === "/engine.bin") await engine;
    return new Response(path);
  });
  const first = request.warm(["/engine.bin", "/manifest.json"]);
  const second = request.warm(["/engine.bin"]);
  await new Promise((resolve) => setTimeout(resolve, 0));
  completeEngine();
  assert.deepEqual(called, ["/engine.bin", "/manifest.json"]);
  await Promise.all([first, second]);
  assert.deepEqual(called, ["/engine.bin", "/manifest.json"]);
});

test("a cached page can load its versioned assets after activating a new release", async () => {
  const request = worker(async () => { throw new Error("offline"); });
  await request.activate();
  const response = await request("/assets/chunk-Oldx1234.js");
  assert.equal(response.status, 200);
  assert.equal(await response.text(), "Previous bundle");
});

test("a visited editor opens from cache when the origin stalls and refreshes once it responds", async () => {
  let completeNetwork, fireTimeout;
  const network = new Promise((resolve) => { completeNetwork = resolve; });
  let calls = 0;
  const request = worker(async () => ++calls === 1 ? network : new Response(null, { status: 503 }), {
    setTimeout: (callback, delay) => {
      assert.equal(delay, slowOrigin.softWaitMs);
      fireTimeout = callback;
      return 1;
    },
    clearTimeout: () => undefined,
  });
  const opening = request(slowOrigin.path, {}, false);
  assert.equal(typeof fireTimeout, "function");
  fireTimeout();
  assert.equal(await (await opening).text(), slowOrigin.cached);
  completeNetwork(new Response(slowOrigin.updated));
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(await (await request(slowOrigin.path)).text(), slowOrigin.updated);
});

test("an unvisited editor waits for its first network response", async () => {
  let completeNetwork, fireTimeout;
  const network = new Promise((resolve) => { completeNetwork = resolve; });
  const request = worker(async () => network, {
    setTimeout: (callback) => { fireTimeout = callback; return 1; },
    clearTimeout: () => undefined,
  });
  const opening = request("/", {}, false);
  fireTimeout();
  const result = await Promise.race([opening, new Promise((resolve) => setTimeout(resolve, 0))]);
  assert.equal(result, undefined);
  completeNetwork(new Response("First visit"));
  assert.equal(await (await opening).text(), "First visit");
});

test("an explicit page reload waits for the current network response", async () => {
  let completeNetwork;
  const network = new Promise((resolve) => { completeNetwork = resolve; });
  const request = worker(() => network, {
    setTimeout: () => { throw new Error("scheduled a fallback for an explicit reload"); },
    clearTimeout: () => undefined,
  });
  const reloading = request("/map", { cache: "reload" }, false);
  completeNetwork(new Response("Reloaded map"));
  assert.equal(await (await reloading).text(), "Reloaded map");
});
