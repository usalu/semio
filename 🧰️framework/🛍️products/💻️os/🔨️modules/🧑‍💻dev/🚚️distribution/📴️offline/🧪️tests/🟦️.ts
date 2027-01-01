/** 🧪️ Runs the staged service worker in a `node:vm` realm against a plain static server: a first install keeps only the start files, the rest follows on request and only then counts as ready, and a changed site is never mixed in. Digests are checked against `node:crypto`. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import mediaRange from "./media-range.json" with { type: "json" };
import activationCleanup from "./activation-cache-cleanup.json" with { type: "json" };
import reconnectFixture from "./offline-reconnect.json" with { type: "json" };
import navigationFallback from "./navigation-fallback.json" with { type: "json" };
import unavailableCache from "./unavailable-cache.json" with { type: "json" };
import { createContext, Script } from "node:vm";
import { releaseSiteV1, stageReleaseV1 } from "../../🏷️release/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import updateScope from "./update-scope.json" with { type: "json" };
import updateTimeout from "./update-timeout.json" with { type: "json" };
import offlineOrder from "./offline-order.json" with { type: "json" };
import storageNotice from "./offline-storage-notice.json" with { type: "json" };

const cacheAddress = (file: { sha256: string; bytes: number }, base: string) => new URL(`__semio/${file.sha256}/${file.bytes}`, base).href;

type WindowClient = { url: string; postMessage: (message: { type: string }, ports?: MessagePort[]) => void };

async function worker(output: string, base: string, active: boolean, entries: Map<string, Response>, clients?: WindowClient[] | (() => Promise<WindowClient[]>), refused?: string | (() => string | undefined), stalled?: string, resumeCache?: Promise<void>) {
  const listeners = new Map<string, (event: any) => void>(), told: { type: string; fetched?: boolean; storage?: boolean }[] = [];
  let updates = 0, activations = 0, claims = 0;
  const lifecycle: string[] = [], cacheNames: string[] = [];
  const refusal = () => typeof refused === "function" ? refused() : refused;
  const checkOperation = async (operation: string) => {
    if (refusal() === operation) throw new Error("Browser refused " + operation);
    if (stalled === operation) await (resumeCache ?? new Promise(() => undefined));
  };
  const store = { match: async (key: string) => { await checkOperation("match"); return entries.get(key)?.clone(); }, put: async (key: string, value: Response) => { if (refusal() === "put" || refusal() === "evict" || stalled === "put") await value.arrayBuffer(); await checkOperation("put"); if (refusal() !== "evict") entries.set(key, value); }, keys: async () => { lifecycle.push("keys"); await checkOperation("keys"); return [...entries.keys()].map(url => ({ url })); }, delete: async (request: { url: string }) => { lifecycle.push("delete"); await checkOperation("delete"); return entries.delete(request.url); } };
  const self = {
    location: { href: new URL("semio-offline.js", base).href },
    registration: { active: active ? {} : null, update: async () => void updates++ },
    clients: { matchAll: async () => typeof clients === "function" ? clients() : clients ?? [{ url: base, postMessage: (message: { type: string }) => told.push(message) }], claim: async () => { lifecycle.push("claim"); claims++; await checkOperation("claim"); } },
    addEventListener: (type: string, listener: (event: any) => void) => listeners.set(type, listener),
    skipWaiting: async () => void activations++,
  };
  const workerTimer = stalled ? (callback: () => void) => setTimeout(callback, 20) : setTimeout;
  const realm = createContext({ self, caches: { open: async (name: string) => { cacheNames.push(name); lifecycle.push("open"); await checkOperation("open"); return store; } }, fetch, Blob, Response, URL, crypto, ReadableStream, MessageChannel, setTimeout: workerTimer, clearTimeout, AbortController, AbortSignal, Uint8Array, console: { warn() {}, error() {} } });
  new Script(await readFile(join(output, "semio-offline.js"), "utf8")).runInContext(realm);
  const dispatch = async (type: string, event: Record<string, unknown> = {}) => {
    let work: Promise<unknown> | undefined;
    listeners.get(type)!({ ...event, waitUntil: (promise: Promise<unknown>) => (work = promise), respondWith: (promise: Promise<Response>) => { const lifetime = work; work = Promise.resolve(promise).then(async response => { await lifetime; return response; }); } });
    return work;
  };
  const get = async (path: string, method = "GET", headers = new Headers()) => await dispatch("fetch", { request: { method, headers, url: new URL(path.split("/").map(encodeURIComponent).join("/"), base).href } }) as Response;
  const visit = async (path: string) => await dispatch("fetch", { request: new Proxy(new Request(new URL(path, base)), { get: (request, key) => key === "mode" ? "navigate" : Reflect.get(request, key, request) }) }) as Response | undefined;
  return { dispatch, get, visit, told, updates: () => updates, activations: () => activations, claims: () => claims, lifecycle, cacheNames };
}

test("a first install keeps the start files, the rest follows and only then is ready, and a changed site is not mixed in", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-"));
  const source = join(root, "distribution"), output = join(root, "release");
  let transient = false;
  const server = createServer(async (request, response) => {
    try {
      const path = decodeURIComponent(request.url!.slice(1));
      if (transient && path === "b/later.js") return void response.writeHead(fixture.transientStatus).end();
      response.end(await readFile(join(output, path)));
    } catch {
      response.writeHead(404).end();
    }
  });
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    const site = releaseSiteV1("draw");
    const release = await stageReleaseV1({ source, output, start: fixture.start, site });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const stored = (entries: Map<string, Response>) => release.files.filter(file => entries.has(cacheAddress(file, base))).map(file => file.path).sort();
    const needed = release.files.filter(file => file.start).map(file => file.path).sort();
    const installFiles = new Set(["manifest.webmanifest", ...site.icons!.map(icon => `icon-${icon.size}.png`)]);
    assert.deepEqual(release.files.filter(file => !file.start && !file.path.startsWith("LICENSES") && !installFiles.has(file.path)).map(file => file.path).sort(), [...fixture.later, site.social!.image].sort());

    const entries = new Map<string, Response>(), first = await worker(output, base, false, entries);
    await first.dispatch("install");
    assert.deepEqual(stored(entries), needed);
    assert.deepEqual(first.cacheNames, [offlineOrder.contentCache]);
    server.close();
    const manifestResponse = await first.get("manifest.webmanifest");
    assert.equal(manifestResponse.status, 200);
    assert.equal(manifestResponse.headers.get("content-type"), "application/manifest+json");
    const manifest = await manifestResponse.json() as { start_url: string; scope: string; display: string; icons: { src: string }[] };
    assert.equal(manifest.start_url, "./");assert.equal(manifest.scope, "./");assert.equal(manifest.display, "standalone");
    for (const icon of manifest.icons) {
      const response = await first.get(icon.src);
      assert.equal(response.status, 200);assert.equal(response.headers.get("content-type"), "image/png");
      assert.deepEqual(new Uint8Array(await response.arrayBuffer()), new Uint8Array(await readFile(join(output, icon.src))));
    }
    const launch = await first.visit("?homescreen=1");
    assert.equal(launch?.status, 200);
    await once(server.listen(Number(new URL(base).port), "127.0.0.1"), "listening");
    first.told.length = 0;
    assert.equal((await first.get(needed[0])).status, 200);
    assert.ok(!first.told.some(message => message.type === "semio.cache-miss"));
    assert.equal(await (await first.get("b/later.js")).text(), fixture.files["b/later.js"]);
    assert.ok(!first.told.some(message => message.type === "semio.ready"));
    await first.dispatch("message", { data: { type: "semio.rest" } });
    assert.equal(stored(entries).length, release.files.length);
    for (const file of release.files) assert.equal(createHash("sha256").update(new Uint8Array(await entries.get(cacheAddress(file, base))!.clone().arrayBuffer())).digest("hex"), file.sha256, file.path);
    assert.equal(first.told.filter(message => message.type === "semio.ready" && message.fetched).length, 1);

    server.close();
    const head = await first.get("a/engine.txt", "HEAD");
    assert.equal(head.status, 200);
    assert.equal(await head.text(), "");
    assert.equal(await (await first.get("a/🖌️font.txt")).text(), fixture.files["a/🖌️font.txt"]);
    const recovered = (await first.visit("editor/scene?zoom=2"))!;
    assert.equal(recovered.status, 200);
    assert.equal(await recovered.text(), await readFile(join(output, "404.html"), "utf8"));
    await once(server.listen(Number(new URL(base).port), "127.0.0.1"), "listening");

    const update = new Map<string, Response>();
    await (await worker(output, base, true, update)).dispatch("install");
    assert.equal(stored(update).length, release.files.length);

    const interrupted = new Map<string, Response>(), old = await worker(output, base, false, interrupted);
    await old.dispatch("install");
    transient = true;
    await old.dispatch("message", { data: { type: "semio.rest" } });
    assert.ok(old.told.some(message => message.type === "semio.rest-stopped"));
    assert.ok(!old.told.some(message => message.type === "semio.stale"));
    assert.equal(old.updates(), 0);

    transient = false;
    assert.equal(await (await old.get("b/later.js")).text(), fixture.files["b/later.js"]);
    const cachedLater = release.files.find(file => file.path === "b/later.js")!;
    interrupted.delete(cacheAddress(cachedLater, base));
    transient = true;
    old.told.length = 0;
    assert.equal((await old.get("b/later.js")).type, "error");
    for (let attempt = 0; attempt < 20 && !old.told.some(message => message.type === "semio.cache-miss"); attempt++) await new Promise(resolve => setTimeout(resolve, 0));
    assert.ok(old.told.some(message => message.type === "semio.cache-miss"));
    transient = false;
    old.told.length = 0;
    interrupted.delete(cacheAddress(cachedLater, base));
    await writeFile(join(output, "b/later.js"), "export const later = 2;");
    await rm(join(output, "a/engine.txt"));
    await old.dispatch("message", { data: { type: "semio.rest" } });
    assert.ok(!old.told.some(message => message.type === "semio.ready"));
    assert.ok(old.told.some(message => message.type === "semio.rest-stopped") && old.told.some(message => message.type === "semio.stale"));
    assert.ok(old.updates() > 0);
    assert.equal((await old.get("b/later.js")).type, "error");
    assert.ok(!stored(interrupted).includes("b/later.js"));
  } finally {
    server.closeAllConnections();
    server.close();
    await rm(root, { recursive: true, force: true });
  }
});


test("an interrupted update retains the old release and retries its verified files", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-update-"));
  const source = join(root, "distribution"), firstOutput = join(root, "first"), nextOutput = join(root, "next");
  let output = firstOutput, interrupt = false;
  const requested: string[] = [];
  const server = createServer(async (request, response) => {
    const path = decodeURIComponent(request.url!.slice(1));
    requested.push(path);
    if (interrupt && path === "b/later.js") return void response.writeHead(503).end();
    try { response.end(await readFile(join(output, path))); } catch { response.writeHead(404).end(); }
  });
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    const firstRelease = await stageReleaseV1({ source, output: firstOutput, start: fixture.start, site: releaseSiteV1("draw") });
    await writeFile(join(source, "b/later.js"), "export const later = 2;");
    const nextRelease = await stageReleaseV1({ source, output: nextOutput, start: fixture.start, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const entries = new Map<string, Response>(), old = await worker(firstOutput, base, false, entries);
    await old.dispatch("install");
    await old.dispatch("message", { data: { type: "semio.rest" } });
    const key = (file: { sha256: string; bytes: number }) => cacheAddress(file, base);
    assert.ok(firstRelease.files.every(file => entries.has(key(file))));
    output = nextOutput;
    interrupt = true;
    await assert.rejects((await worker(nextOutput, base, true, entries)).dispatch("install"), /release.fetch-failed 503/);
    assert.ok(firstRelease.files.every(file => entries.has(key(file))));
    assert.equal(await (await old.get("b/later.js")).text(), fixture.files["b/later.js"]);
    interrupt = false;
    requested.length = 0;
    await (await worker(nextOutput, base, true, entries)).dispatch("install");
    assert.ok(nextRelease.files.every(file => entries.has(key(file))));
    assert.deepEqual(requested, ["b/later.js"]);
    assert.equal(await (await old.get("b/later.js")).text(), fixture.files["b/later.js"]);
    assert.equal(await (await (await worker(nextOutput, base, true, entries)).get("b/later.js")).text(), "export const later = 2;");
  } finally {
    server.closeAllConnections();
    server.close();
    await rm(root, { recursive: true, force: true });
  }
});


test("activation preserves shared content for other release generations and scopes", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-scopes-"));
  const source = join(root, "distribution"), output = join(root, "release");
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    const release = await stageReleaseV1({ source, output, start: fixture.start, site: releaseSiteV1("draw") });
    const base = "https://example.test/draw/", own = cacheAddress(release.files[0]!, base);
    const obsolete = new URL("__semio/obsolete", base).href, foreign = "https://example.test/other/__semio/blob";
    const entries = new Map([[own, new Response("own")], [obsolete, new Response("obsolete")], [foreign, new Response("foreign")]]);
    const app = await worker(output, base, true, entries);
    await app.dispatch("activate");
    assert.deepEqual(app.lifecycle, offlineOrder.activationSequence);
    assert.ok(entries.has(own));
    assert.ok(entries.has(obsolete));
    assert.ok(entries.has(foreign));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});



for (const { operation, failure } of activationCleanup) test(`activation completes safely when ${operation} fails via ${failure}`, { timeout: 800 }, async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "worker-activation-"));
  const source = join(root, "distribution"), output = join(root, "release");
  try {
    await mkdir(join(source, "b"), { recursive: true });
    await writeFile(join(source, "index.html"), fixture.page);
    await writeFile(join(source, "b", "entry.js"), fixture.files["b/entry.js"]);
    const release = await stageReleaseV1({ source, output, site: releaseSiteV1("draw") });
    const base = "https://draw.example/";
    const content = release.files.find(file => file.path === "b/entry.js")!;
    const current = cacheAddress(content, base);
    const entries = new Map([
      [current, new Response(fixture.files["b/entry.js"])],
      [new URL("__semio/obsolete", base).href, new Response("obsolete")],
      [new URL("__semio/another-obsolete", base).href, new Response("another obsolete")],
      ["https://draw.example/another/__semio/blob", new Response("foreign")],
    ]);
    let resume!: () => void;
    const held = new Promise<void>(resolve => { resume = resolve; });
    const app = await worker(output, base, true, entries, undefined, failure === "reject" ? operation : undefined, failure === "stall" ? operation : undefined, held);
    await app.dispatch("activate");
    assert.equal(app.claims(), 1);
    assert.ok(entries.has(current));
    assert.ok(entries.has("https://draw.example/another/__semio/blob"));
    assert.deepEqual(app.told, []);
    assert.deepEqual(app.lifecycle, offlineOrder.activationSequence);
    assert.equal(entries.size, 4);
    resume();
    const response = entries.get(current)!.clone();
    const bytes = Buffer.from(await response.arrayBuffer());
    assert.equal(createHash("sha256").update(bytes).digest("hex"), content.sha256);
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("deduplicated content uses the requested path MIME for GET, HEAD and offline recovery", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-mime-"));
  const source = join(root, "distribution"), output = join(root, "release");
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files, "alias.js": "same", "alias.css": "same", "alias.otf": "same", "alias.webmanifest": "same" })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    const release = await stageReleaseV1({ source, output, site: releaseSiteV1("draw") });
    const aliases = release.files.filter(file => file.path.startsWith("alias."));
    assert.equal(new Set(aliases.map(file => file.sha256)).size, 1);
    const base = "http://127.0.0.1:1/", key = cacheAddress(aliases[0]!, base);
    const fallback = release.files.find(file => file.path === "404.html")!;
    const entries = new Map([[key, new Response("same", { headers: { "content-type": "text/plain" } })], [cacheAddress(fallback, base), new Response(await readFile(join(output, "404.html")), { headers: { "content-type": "text/plain" } })]]);
    const app = await worker(output, base, true, entries);
    for (const [path, type] of [["alias.js", "text/javascript; charset=utf-8"], ["alias.css", "text/css; charset=utf-8"], ["alias.otf", "font/otf"], ["alias.webmanifest", "application/manifest+json"]]) {
      const response = await app.get(path), head = await app.get(path, "HEAD");
      assert.equal(response.headers.get("content-type"), type);
      assert.equal(head.headers.get("content-type"), type);
      assert.equal(await response.text(), "same");
      assert.equal(await head.text(), "");
    }
    assert.equal(entries.size, 2);
    assert.equal((await app.visit("missing"))!.headers.get("content-type"), "text/html; charset=utf-8");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});


test("concurrent update requests prepare each tab in the application scope once", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-update-scope-"));
  const source = join(root, "distribution"), output = join(root, "release");
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    await stageReleaseV1({ source, output, start: fixture.start, site: releaseSiteV1("draw") });
    const prepared: string[] = [], refused: string[] = [];
    let saveReady = false;
    const clients = updateScope.clients.map(({ url, ready }) => ({
      url,
      postMessage(message: { type: string }, ports?: MessagePort[]) {
        assert.equal(message.type, "semio.prepare");
        prepared.push(url);
        ports![0]!.postMessage(ready && saveReady);
        ports![0]!.close();
      },
    }));
    const waiting = await worker(output, updateScope.base, true, new Map(), clients);
    const request = {
      data: { type: "semio.update" },
      source: { postMessage: (message: { type: string }) => refused.push(message.type) },
    };
    await waiting.dispatch("message", request);
    assert.deepEqual(prepared.splice(0), updateScope.prepare);
    assert.deepEqual(refused.splice(0), ["semio.update-refused"]);
    assert.equal(waiting.activations(), 0);

    saveReady = true;
    await Promise.all(Array.from({ length: updateScope.requests }, () => waiting.dispatch("message", request)));
    assert.deepEqual(prepared, updateScope.prepare);
    assert.deepEqual(refused, []);
    assert.equal(waiting.activations(), 1);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("refill progress cannot overtake its ready notice", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const unavailableCache ="), source.indexOf("const cacheOperation ="))
    + source.slice(source.indexOf("const advisoryWindows ="), source.indexOf("const changed ="))
    + source.slice(source.indexOf("let resting;"), source.indexOf("const prepared ="));
  const sent: string[] = [];
  let release!: () => void;
  const delayed = new Promise<void>(resolve => { release = resolve; });
  let visits = 0;
  const clients = [{ postMessage: (message: { type: string }) => sent.push(message.type) }];
  const task = new Script(code + "\nrest();").runInNewContext({
    RELEASE: {}, BASE: "https://draw.example/", CONTENT: "cache", flights: new Map(), AbortController, setTimeout, clearTimeout, changed: () => false, contentStore: async () => ({}),
    windows: async () => { if (++visits === 1) await delayed; return clients; },
    fetch: async () => new Response("file"),
    fillReleaseV1: async (_: unknown, options: { fetchFile: () => Promise<Response>; progress: (value: { done: number; total: number }) => void }) => {
      await options.fetchFile();
      options.progress({ done: 1, total: 1 });
    },
    console: { warn(error: unknown) { throw error; } },
  }) as Promise<void>;
  for (let i = 0; i < 10; i++) await Promise.resolve();
  assert.deepEqual(sent, offlineOrder.beforeRelease);
  release();
  await task;
  assert.deepEqual(sent, offlineOrder.afterRelease);
});

type ServeAsset = (file: object, background: (task: Promise<unknown>) => void) => Promise<Response>;

async function serveAndDeliver(serve: ServeAsset, file: object): Promise<Response> {
  const deliveries: Promise<unknown>[] = [];
  const response = await serve(file, task => deliveries.push(task));
  await Promise.all(deliveries);
  return response;
}

test("a foreground miss invalidates an in-flight refill confirmation", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const unavailableCache ="), source.indexOf("const starting ="))
    + source.slice(source.indexOf("const advisoryWindows ="), source.indexOf("const prepared ="));
  const sent: string[] = [];
  let release!: () => void, entered!: () => void;
  const delayed = new Promise<void>(resolve => { release = resolve; });
  const waiting = new Promise<void>(resolve => { entered = resolve; });
  let visits = 0, passes = 0, repaired = false;
  const clients = [{ postMessage: (message: { type: string }) => sent.push(message.type) }];
  const realm = createContext({
    RELEASE: { all: true }, BASE: "https://draw.example/", CONTENT: "cache", flights: new Map(), Response, AbortController, setTimeout, clearTimeout,
    caches: { open: async () => ({ match: async () => undefined }) },
    matchReleaseBodyV1: async () => undefined, windows: async () => { if (++visits === 1) { entered(); await delayed; } return clients; },
    fillReleaseV1: async (release: { all?: boolean }) => { if (!release.all) throw new TypeError("offline"); if (++passes === 2) repaired = true; },
    console: { warn() {} },
  });
  const api = new Script(code + "\n({ rest, served });").runInContext(realm) as { rest: () => Promise<void>; served: ServeAsset };
  const filling = api.rest();
  await waiting;
  assert.equal((await serveAndDeliver(api.served, { path: "later.js" })).type, "error");
  release();
  await filling;
  for (let i = 0; i < 10; i++) await Promise.resolve();
  assert.equal(passes, 2);
  assert.equal(repaired, true);
  assert.deepEqual(sent, offlineOrder.racingMiss);
});

test("concurrent foreground misses share one notification", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const unavailableCache ="), source.indexOf("const starting ="))
    + source.slice(source.indexOf("const advisoryWindows ="), source.indexOf("let resting;"));
  const sent: string[] = [];
  let release!: () => void, entered!: () => void;
  const delayed = new Promise<void>(resolve => { release = resolve; });
  const waiting = new Promise<void>(resolve => { entered = resolve; });
  let visits = 0;
  const realm = createContext({
    BASE: "https://draw.example/", CONTENT: "cache", flights: new Map(), Response, setTimeout, clearTimeout,
    caches: { open: async () => ({ match: async () => undefined }) }, matchReleaseBodyV1: async () => undefined,
    windows: async () => { visits++; entered(); await delayed; return [{ postMessage: (message: { type: string }) => sent.push(message.type) }]; },
    fillReleaseV1: async () => { throw new TypeError("offline"); }, console: { warn() {} },
  });
  const serve = new Script(code + "\nserved;").runInContext(realm) as ServeAsset;
  const first = serveAndDeliver(serve, { path: "a.js" }), second = serveAndDeliver(serve, { path: "b.js" });
  await waiting;
  for (let i = 0; i < 10; i++) await Promise.resolve();
  assert.equal(visits, 1);
  release();
  assert.deepEqual((await Promise.all([first, second])).map(response => response.type), ["error", "error"]);
  assert.deepEqual(sent, offlineOrder.coalesced);
});

test("a second foreground miss stops the bounded refill retry", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const unavailableCache ="), source.indexOf("const starting ="))
    + source.slice(source.indexOf("const advisoryWindows ="), source.indexOf("const prepared ="));
  const sent: string[] = [];
  const releases: (() => void)[] = [], entered: (() => void)[] = [];
  const blocked = [0, 1].map(() => new Promise<void>(resolve => releases.push(resolve)));
  const waiting = [0, 1].map(() => new Promise<void>(resolve => entered.push(resolve)));
  let visits = 0, passes = 0;
  const clients = [{ postMessage: (message: { type: string }) => sent.push(message.type) }];
  const realm = createContext({
    RELEASE: { all: true }, BASE: "https://draw.example/", CONTENT: "cache", flights: new Map(), Response, AbortController, setTimeout, clearTimeout,
    caches: { open: async () => ({ match: async () => undefined }) }, matchReleaseBodyV1: async () => undefined,
    windows: async () => { const visit = ++visits; if (visit === 1 || visit === 3) { const i = (visit - 1) / 2; entered[i](); await blocked[i]; } return clients; },
    fillReleaseV1: async (release: { all?: boolean }) => { if (!release.all) throw new TypeError("offline"); passes++; },
    console: { warn() {} },
  });
  const api = new Script(code + "\n({ rest, served });").runInContext(realm) as { rest: () => Promise<void>; served: ServeAsset };
  const filling = api.rest();
  await waiting[0];
  assert.equal((await serveAndDeliver(api.served, { path: "a.js" })).type, "error");
  releases[0]();
  await waiting[1];
  assert.equal((await serveAndDeliver(api.served, { path: "b.js" })).type, "error");
  releases[1]();
  await filling;
  assert.equal(passes, 2);
  assert.deepEqual(sent, offlineOrder.twiceInvalidated);
});

test("a failed retry stops without a third refill", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const unavailableCache ="), source.indexOf("const starting ="))
    + source.slice(source.indexOf("const advisoryWindows ="), source.indexOf("const prepared ="));
  const sent: string[] = [];
  let release!: () => void, entered!: () => void;
  const delayed = new Promise<void>(resolve => { release = resolve; });
  const waiting = new Promise<void>(resolve => { entered = resolve; });
  let visits = 0, passes = 0;
  const clients = [{ postMessage: (message: { type: string }) => sent.push(message.type) }];
  const realm = createContext({
    RELEASE: { all: true }, BASE: "https://draw.example/", CONTENT: "cache", flights: new Map(), Response, AbortController, setTimeout, clearTimeout,
    caches: { open: async () => ({ match: async () => undefined }) }, matchReleaseBodyV1: async () => undefined,
    windows: async () => { if (++visits === 1) { entered(); await delayed; } return clients; },
    fillReleaseV1: async (release: { all?: boolean }) => { if (!release.all || ++passes === 2) throw new TypeError("offline"); },
    console: { warn() {} },
  });
  const api = new Script(code + "\n({ rest, served });").runInContext(realm) as { rest: () => Promise<void>; served: ServeAsset };
  const filling = api.rest();
  await waiting;
  assert.equal((await serveAndDeliver(api.served, { path: "later.js" })).type, "error");
  release();
  await filling;
  assert.equal(passes, 2);
  assert.deepEqual(sent, offlineOrder.retryFailure);
});

test("serves verified cached video byte ranges offline", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-media-range-"));
  const source = join(root, "distribution"), output = join(root, "release");
  try {
    await mkdir(source);
    await writeFile(join(source, "index.html"), fixture.page.replace("/b/entry.js", "/draw.js"));
    await writeFile(join(source, "draw.js"), "export {};");
    const bytes = Buffer.from(mediaRange.hex, "hex");
    await writeFile(join(source, mediaRange.path), bytes);
    await writeFile(join(source, mediaRange.packedPath), gzipSync(bytes));
    const release = await stageReleaseV1({
      source, output, site: releaseSiteV1("draw"),
    });
    const file = release.files.find(row => row.path === mediaRange.path)!;
    const base = "https://draw.example/";
    const packed = release.files.find(row => row.path === mediaRange.packedPath)!;
    let offset = 0;
    const stream = new ReadableStream<Uint8Array>({
      pull(controller) {
        if (offset >= bytes.length) return controller.close();
        const chunk = bytes.subarray(offset, offset + 3);
        controller.enqueue(chunk);
        offset += chunk.byteLength;
      },
    });
    assert(packed.content);
    assert.equal(cacheAddress(packed.content, base), cacheAddress(file, base));
    const entries = new Map([[cacheAddress(file, base), new Response(stream)]]);
    const app = await worker(output, base, true, entries);
    for (const step of mediaRange.requests) {
      const headers = new Headers({ range: step.range, ...(step.ifRange ? { "if-range": step.ifRange } : {}) });
      const response = await app.get(mediaRange.path, step.method, headers);
      assert.equal(response.status, step.status, step.range);
      const body = Buffer.from(await response.arrayBuffer());
      assert.equal(body.toString("hex"), step.contents);
      if (step.status === 416) {
        assert.equal(response.headers.get("content-range"), "bytes */" + bytes.length);
        continue;
      }
      assert.equal(response.headers.get("content-type"), mediaRange.mime);
      assert.equal(response.headers.get("accept-ranges"), "bytes");
      assert.equal(Number(response.headers.get("content-length")), step.method === "HEAD" ? bytes.length : body.length);
      assert.equal(response.headers.get("content-range"), step.contentRange ?? null);
    }
    const decoded = await app.get(mediaRange.packedPath, "GET", new Headers({ range: "bytes=0-3" }));
    assert.equal(decoded.status, 200);
    assert.equal(decoded.headers.get("accept-ranges"), null);
    assert.equal(decoded.headers.get("content-range"), null);
    assert.deepEqual(Buffer.from(await decoded.arrayBuffer()), bytes);
    assert.equal(entries.size, 1);
  } finally { await rm(root, { recursive: true, force: true }); }
});

for (const { operation, problem, fetches, methods } of unavailableCache) test(`serves verified online assets when CacheStorage ${operation} ${problem}`, { timeout: 2000 }, async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "worker-cache-denied-"));
  const source = join(root, "distribution"), output = join(root, "release");
  const content = "export const drawing = true;";
  let corrupt = false, loads = 0;
  const server = createServer((request, response) => {
    if (request.url === "/draw.js") { loads++; return void response.end(corrupt ? content.toUpperCase() : content); }
    response.writeHead(404).end();
  });
  try {
    await mkdir(source);
    await writeFile(join(source, "index.html"), fixture.page.replace("/b/entry.js", "/draw.js"));
    await writeFile(join(source, "draw.js"), content);
    const release = await stageReleaseV1({ source, output, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const entries = new Map<string, Response>();
    const app = await worker(output, base, true, entries, undefined, problem === "fails" ? operation : problem === "evicts" ? "evict" : undefined, problem === "stalls" ? operation : undefined);
    const replies = await Promise.all(methods.map(method => app.get("draw.js", method)));
    assert.equal(loads, fetches);
    for (const [index, response] of replies.entries()) {
      assert.equal(response.status, 200);
      assert.equal(response.headers.get("content-type"), "text/javascript; charset=utf-8");
      assert.equal(response.headers.get("content-length"), String(Buffer.byteLength(content)));
      const data = Buffer.from(await response.arrayBuffer());
      if (methods[index] === "HEAD") assert.equal(data.length, 0);
      else {
        assert.equal(data.toString(), content);
        assert.equal(createHash("sha256").update(data).digest("hex"), release.files.find(file => file.path === "draw.js")?.sha256);
      }
    }
    assert.equal(entries.size, 0);
    assert.ok(app.told.some(message => message.type === "semio.cache-miss"));
    corrupt = true;
    const results = await Promise.all(methods.map(async method => ({ method, response: await app.get("draw.js", method) })));
    for (const { method, response } of results) {
      if (method === "HEAD") {
        assert.equal(response.status, 200);
        assert.equal(response.headers.get("content-length"), String(Buffer.byteLength(content)));
        assert.equal(response.body, null);
      } else {
        assert.equal(response.type, "error");
      }
    }
    assert.equal(loads, fetches + 1);
    assert.equal(app.updates(), 1);
    assert.equal(entries.size, 0);
    assert.ok(!app.told.some(message => message.type === "semio.ready"));
  } finally { server.close(); await rm(root, { recursive: true, force: true }); }
});

test("a controlled Draw deep link uses the pinned shell when Pages sends its new fallback", async () => {
  const cases = navigationFallback.requests, stalled = navigationFallback.stalled;
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "worker-navigation-"));
  const source = join(root, "distribution"), output = join(root, "release");
  const server = createServer((request, response) => {
    if (request.url === "/" + stalled.path) return;
    const row = cases.find(({ path }) => request.url === "/" + path);
    if (row) response.writeHead(row.originStatus).end(row.originBody);
    else response.writeHead(404).end();
  });
  try {
    await mkdir(join(source, "b"), { recursive: true });
    await writeFile(join(source, "index.html"), fixture.page);
    await writeFile(join(source, "b", "entry.js"), "export {};");
    const release = await stageReleaseV1({ source, output, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const fallback = release.files.find(file => file.path === "404.html")!;
    const expected = await readFile(join(output, "404.html"));
    assert.equal(createHash("sha256").update(expected).digest("hex"), fallback.sha256);
    const entries = new Map([[cacheAddress(fallback, base), new Response(expected)]]);
    const app = await worker(output, base, true, entries);
    for (const row of cases) {
      const result = await app.visit(row.path);
      assert.equal(result?.status, row.workerStatus, row.path);
      if (row.workerRelease) assert.equal(result?.headers.get("content-type"), "text/html; charset=utf-8");
      assert.equal(await result?.text(), row.workerRelease ? expected.toString() : row.originBody);
    }
    const recovering = await worker(output, base, true, entries, undefined, undefined, "navigation");
    let guard: ReturnType<typeof setTimeout> | undefined;
    try {
      const fallbackResult = await Promise.race([recovering.visit(stalled.path), new Promise<never>((_, reject) => {
        guard = setTimeout(() => reject(new Error("a stalled network navigation blocked the cached release")), stalled.testDeadline);
      })]);
      assert.equal(fallbackResult?.status, stalled.workerStatus);
      assert.equal(fallbackResult?.headers.get("content-type"), "text/html; charset=utf-8");
      assert.equal(await fallbackResult?.text(), expected.toString());
    } finally { clearTimeout(guard); }
  } finally { server.closeAllConnections(); server.close(); await rm(root, { recursive: true, force: true }); }
});

test("the staged worker resumes offline preparation after reconnecting during a failed transfer", { timeout: 5000 }, async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "worker-reconnect-"));
  const source = join(root, "distribution"), output = join(root, "release");
  const requested = new Map<string, number>();
  const delayedPath = fixture.later.at(-1)!;
  let entered!: () => void, resume!: () => void;
  const waiting = new Promise<void>(resolve => { entered = resolve; });
  const held = new Promise<void>(resolve => { resume = resolve; });
  const server = createServer(async (request, response) => {
    const path = decodeURIComponent(new URL(request.url!, "http://localhost").pathname.slice(1));
    const count = (requested.get(path) ?? 0) + 1;
    requested.set(path, count);
    if (path === delayedPath && count === 1) {
      entered();
      await held;
      return void response.writeHead(fixture.transientStatus).end();
    }
    try { response.end(await readFile(join(output, path))); }
    catch { response.writeHead(404).end(); }
  });
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    const release = await stageReleaseV1({ source, output, start: fixture.start, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const retained = release.files.find(file => file.path === "b/entry.js");
    assert.ok(retained);
    const keyOf = (file: { sha256: string; bytes: number }) => cacheAddress(file, base);
    const entries = new Map([[keyOf(retained), new Response(await readFile(join(output, retained.path)))]]);
    const app = await worker(output, base, true, entries);
    const started = app.dispatch("message", { data: { type: "semio.rest" } });
    await waiting;
    const online = app.dispatch("message", { data: reconnectFixture.message });
    assert.equal(requested.get(delayedPath), 1);
    resume();
    await Promise.all([started, online]);
    assert.equal(requested.get(delayedPath), 2);
    assert.ok(!requested.has(retained.path));
    assert.ok(release.files.every(file => entries.has(keyOf(file))));
    assert.deepEqual(app.told.filter(message => message.type === "semio.ready").map(message => message.fetched), [true]);
  } finally { resume(); server.closeAllConnections(); server.close(); await rm(root, { recursive: true, force: true }); }
});

for (const row of updateTimeout) test(`an update recovers after ${row.stall} stalls`, async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-update-deadline-"));
  const source = join(root, "distribution"), output = join(root, "release");
  const discovery = Promise.withResolvers<WindowClient[]>();
  let guard: ReturnType<typeof setTimeout> | undefined;
  try {
    for (const [path, text] of Object.entries({ "index.html": fixture.page, ...fixture.files })) {
      await mkdir(dirname(join(source, path)), { recursive: true });
      await writeFile(join(source, path), text);
    }
    await stageReleaseV1({ source, output, start: fixture.start, site: releaseSiteV1("draw") });
    let requests = 0, acknowledgements = 0, retrying = false;
    const client = {
      url: updateScope.base,
      postMessage(message: { type: string }, ports?: MessagePort[]) {
        assert.equal(message.type, "semio.prepare");
        acknowledgements++;
        const port = ports![0]!;
        if (retrying) port.postMessage(true);
        port.close();
      },
    };
    const waiting = await worker(output, updateScope.base, true, new Map(), async () => {
      if (++requests === 1 && row.stall === "tab discovery") return discovery.promise;
      return [client];
    }, undefined, "clients");
    const refused: object[] = [];
    const update = {
      data: { type: "semio.update", requestId: 7 },
      source: { postMessage: (message: object) => refused.push(message) },
    };
    await Promise.race([
      waiting.dispatch("message", update),
      new Promise<never>((_, reject) => {
        guard = setTimeout(() => reject(new Error("update had no deadline")), 250);
      }),
    ]);
    assert.deepEqual(refused.map(row => ({...row})), [{ type: "semio.update-refused", requestId: 7, unavailable: true, activation: false }]);
    assert.equal(waiting.activations(), 0);
    discovery.resolve([client]);
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(acknowledgements, row.initialAcknowledgements);
    retrying = true;
    await waiting.dispatch("message", update);
    assert.equal(acknowledgements, row.initialAcknowledgements + 1);
    assert.equal(waiting.activations(), 1);
    assert.equal(refused.length, 1);
  } finally {
    clearTimeout(guard);
    discovery.resolve([]);
    await rm(root, { recursive: true, force: true });
  }
});

for (const row of storageNotice.worker) test(`offline refill reports ${row.operation} refusal accurately`, { timeout: 5000 }, async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-storage-notice-"));
  const source = join(root, "distribution"), output = join(root, "release");
  let refusal: string | undefined = row.operation === "network" ? undefined : row.operation;
  let network = row.operation === "network";
  const server = createServer(async (request, response) => {
    if (network) return void response.writeHead(503).end();
    try { response.end(await readFile(join(output, decodeURIComponent(request.url!.slice(1))))); }
    catch { response.writeHead(404).end(); }
  });
  try {
    await mkdir(join(source, "b"), { recursive: true });
    await writeFile(join(source, "index.html"), fixture.page);
    await writeFile(join(source, "b", "entry.js"), "export {};");
    await stageReleaseV1({ source, output, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    const app = await worker(output, base, true, new Map(), undefined, () => refusal);
    await app.dispatch("message", { data: { type: "semio.rest" } });
    const stopped = app.told.find(message => message.type === "semio.rest-stopped");
    assert.ok(stopped);
    assert.equal(stopped.storage === true, row.storage);
    assert.ok(!app.told.some(message => message.type === "semio.ready"));
    refusal = undefined; network = false; app.told.length = 0;
    await app.dispatch("message", { data: { type: "semio.rest", resume: true } });
    assert.ok(app.told.some(message => message.type === "semio.ready"));
  } finally { server.closeAllConnections(); server.close(); await rm(root, { recursive: true, force: true }); }
});

test("a retry posted during the failure advisory starts after that refill ends", { timeout: 5000 }, async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "offline-immediate-retry-"));
  const source = join(root, "distribution"), output = join(root, "release");
  const server = createServer(async (request, response) => {
    try { response.end(await readFile(join(output, decodeURIComponent(request.url!.slice(1))))); }
    catch { response.writeHead(404).end(); }
  });
  try {
    await mkdir(join(source, "b"), { recursive: true });
    await writeFile(join(source, "index.html"), fixture.page);
    await writeFile(join(source, "b", "entry.js"), "export {};");
    await stageReleaseV1({ source, output, site: releaseSiteV1("draw") });
    await once(server.listen(0, "127.0.0.1"), "listening");
    const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
    let refusal: string | undefined = "open", retried: Promise<unknown> | undefined;
    const messages: { type: string; storage?: boolean }[] = [];
    let app: Awaited<ReturnType<typeof worker>>;
    const client = { url: base, postMessage: (message: { type: string; storage?: boolean }) => {
      messages.push(message);
      if (message.type === "semio.rest-stopped" && message.storage && !retried) {
        refusal = undefined;
        retried = app.dispatch("message", { data: { type: "semio.rest", resume: true }, source: client });
      }
    } };
    app = await worker(output, base, true, new Map(), [client], () => refusal);
    await app.dispatch("message", { data: { type: "semio.rest" }, source: client });
    assert.ok(retried);
    await retried;
    assert.ok(messages.some(message => message.type === "semio.ready"));
  } finally { server.closeAllConnections(); server.close(); await rm(root, { recursive: true, force: true }); }
});
