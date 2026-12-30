import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { cp, mkdir, mkdtemp, readFile, rename, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { gunzipSync } from "node:zlib";
import Ajv from "ajv";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
import { evaluateGeneratedSourceV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import { PACKED_SITE_POLICY_V1 as policy, packStaticSite } from "../🟦️.ts";
import { createPackedCoreLoaderV1 } from "../📥️loader/🟦️.ts";
import type { PackedDeferredLoadEvent } from "../📨️protocol/🟦️.ts";
import { browserSupportV1, unsupportedBrowserScriptV1, watchPackedLoadsV1 } from "../🪟️notice/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const quick = { ...policy, retryDelayMs: 1 };
const testScope = fixture.scopes[0]!;
const testChannel = policy.channel + ":" + testScope;
const settle = () => new Promise((resolve) => setTimeout(resolve, 30));
const pendingOperations = new WeakMap<BroadcastChannel, Map<string, number>>();
function observed(channel: BroadcastChannel): BroadcastChannel {
  const operations = new Map<string, number>(); pendingOperations.set(channel, operations);
  channel.addEventListener("message", ({ data }) => { if (data?.kind !== "deferred-load") return; if (["ready", "cancelled", "failed"].includes(data.stage)) operations.delete(data.operationId); else operations.set(data.operationId, data.attempt); });
  return channel;
}
async function cancelCurrent(channel: BroadcastChannel): Promise<void> {
  for (let tries = 0; tries < 100; tries++) { const item = [...(pendingOperations.get(channel) ?? [])].at(-1); if (item) { channel.postMessage({ kind: "deferred-load-command", operationId: item[0], attempt: item[1], action: "cancel" }); return; } await settle(); }
  throw Error("No active packed operation");
}


function paddedModule(): Buffer {
  const noise = Buffer.alloc(fixture.paddingBytes);
  for (let index = 0, seed = 1; index < noise.length; index += 1) noise[index] = (seed = (seed * 48271) % 2147483647) & 255;
  const body = Buffer.concat([Buffer.from([1, 0x70]), noise]);
  return Buffer.concat([Buffer.from(fixture.moduleHex, "hex"), Buffer.from([0, (body.length & 127) | 128, body.length >> 7]), body]);
}

async function site() {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "packed-"));
  for (const [path, bytes] of [[fixture.core, paddedModule()], [fixture.untouched[0]!, Buffer.from(fixture.moduleHex, "hex")], [fixture.untouched[1]!, Buffer.from("<!doctype html>")]] as const) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), bytes);
  }
  return root;
}

async function serve(root: string, broken?: string, manifestFailure: number | "stall" | "reset" | "invalid-json" = 0, rangeRefusal = 0) {
  const requests: string[] = [], ranges: string[] = [], abandoned: string[] = [];
  let breaks = broken ? 1 : 0;
  const server = createServer(async (request, response) => {
    const path = decodeURIComponent(new URL(request.url!, "http://host").pathname).slice(1);
    requests.push(path);
    if (path === policy.manifestFile && manifestFailure) {
      const failure = manifestFailure;
      manifestFailure = 0;
      const unavailable = (status: number) => response.writeHead(status, { "Content-Type": "text/html" }).end("Unavailable");
      if (failure === "stall") {
        const delayed = setTimeout(() => unavailable(503), 900);
        response.once("close", () => {
          clearTimeout(delayed);
          if (!response.writableEnded) abandoned.push(path);
        });
      } else if (failure === "reset") response.destroy();
      else if (failure === "invalid-json") response.writeHead(200, { "Content-Type": "application/json" }).end("[");
      else unavailable(failure);
      return;
    }
    const bytes = await readFile(join(root, path)).catch(() => undefined);
    if (!bytes) response.writeHead(404, { "Content-Type": "text/html" }).end();
    else {
      const type = path.endsWith(".json") ? "application/json" : path.endsWith(".wasm") ? "application/wasm" : "application/octet-stream";
      const from = Number(/^bytes=(\d+)-$/u.exec(request.headers.range ?? "")?.[1] ?? 0);
      if (from) {
        ranges.push(path + " " + from);
        if (rangeRefusal && path === broken) {
          response.writeHead(rangeRefusal, { "Content-Range": `bytes */${bytes.length}` }).end();
          return;
        }
      }
      response.writeHead(from ? 206 : 200, { "Content-Type": type, "Content-Length": bytes.length - from, ...(from ? { "Content-Range": `bytes ${from}-${bytes.length - 1}/${bytes.length}` } : {}) });
      if (path === broken && breaks-- > 0) response.write(bytes.subarray(0, fixture.resume.deliveredBytes), () => void setTimeout(() => response.socket!.destroy(), 50));
      else response.end(bytes.subarray(from));
    }
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const address = server.address() as { port: number };
  const core = `http://127.0.0.1:${address.port}/${fixture.core.split("/").map(encodeURIComponent).join("/")}?h=1`;
  return { requests, ranges, abandoned, core, close: async () => { const closed = once(server, "close"); server.close(); server.closeAllConnections(); await closed; } };
}

function memoryCaches() {
  const stores = new Map<string, Map<string, Uint8Array>>();
  const open = async (name: string) => {
    const store = stores.get(name) ?? stores.set(name, new Map()).get(name)!;
    return {
      match: async (url: string) => (store.has(url) ? new Response(store.get(url)!.slice()) : undefined),
      put: async (url: string, response: Response) => void store.set(url, new Uint8Array(await response.arrayBuffer())),
      delete: async (url: string) => store.delete(url),
    };
  };
  return { stores, open, keys: async () => [...stores.keys()], delete: async (name: string) => stores.delete(name) };
}

const compiled = async (module: WebAssembly.Module) => ((await WebAssembly.instantiate(module)).exports.ans as () => number)();

test("packing writes hashed gzip parts that third-party readers reassemble, and nothing else changes", async () => {
  const root = await site();
  try {
    const original = paddedModule(), steps: number[] = [];
    const files = await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes, progress: (step) => void steps.push(step.doneBytes) });
    const manifest = JSON.parse(await readFile(join(root, policy.manifestFile), "utf8"));
    const ajv = new Ajv({ allowUnionTypes: true });
    assert.ok(ajv.validate(schema, manifest), ajv.errorsText());
    assert.equal(manifest.files.length, 1);
    const [entry] = manifest.files;
    assert.equal(entry.path, fixture.core);
    assert.equal(entry.bytes, original.length);
    assert.equal(entry.sha256, createHash("sha256").update(original).digest("hex"));
    assert.ok(entry.parts.length > 1);
    const parts = await Promise.all(entry.parts.map((part: { path: string }) => readFile(join(root, part.path))));
    for (const [index, bytes] of parts.entries()) {
      assert.ok(bytes.length <= fixture.partBytes && bytes.length === entry.parts[index].bytes);
      assert.equal(createHash("sha256").update(bytes).digest("hex"), entry.parts[index].sha256);
    }
    assert.deepEqual(gunzipSync(Buffer.concat(parts)), original);
    assert.equal(steps.at(-1), original.length);
    await assert.rejects(stat(join(root, fixture.core)), { code: "ENOENT" });
    assert.deepEqual(files.map((file) => file.path).sort(), [...fixture.untouched, policy.manifestFile, ...entry.parts.map((part: { path: string }) => part.path)].sort());
    for (const file of files) assert.equal(file.bytes, (await stat(join(root, file.path))).size);
    assert.deepEqual(await packStaticSite(root), files);
    await writeFile(join(root, fixture.core), original);
    await assert.rejects(packStaticSite(root, { minimumPackedBytes: fixture.minimumPackedBytes }), /stale-manifest/u);
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("packing refuses files above the host limit and leaves the site untouched when stopped", async () => {
  const root = await site();
  try {
    await assert.rejects(packStaticSite(root, { hostFileBytes: 8, partBytes: 8, minimumPackedBytes: fixture.minimumPackedBytes }), /file-over-host-limit/u);
    const controller = new AbortController();
    await assert.rejects(packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes, signal: controller.signal, progress: () => controller.abort() }));
    assert.equal((await stat(join(root, fixture.core))).size, paddedModule().length);
    await assert.rejects(stat(join(root, policy.manifestFile)), { code: "ENOENT" });
    await assert.rejects(stat(join(root, fixture.core + ".gz.000")), { code: "ENOENT" });
    await assert.rejects(packStaticSite(root, { hostSiteBytes: 16, minimumPackedBytes: fixture.minimumPackedBytes }), /site-over-host-limit/u);
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("an installation below the origin loads the manifest and parts below its asset root", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "packed-host-"));
  const source = await site(), prefix = "/r/release-a/";
  const destination = join(root, prefix);
  await mkdir(dirname(destination), { recursive: true });
  await rename(source, destination);
  const server = await serve(root);
  const core = new URL(server.core);
  core.pathname = prefix + core.pathname.slice(1);
  const loader = createPackedCoreLoaderV1(quick, undefined, prefix);
  const nextPrefix = "/r/release-b/";
  const next = createPackedCoreLoaderV1(quick, undefined, nextPrefix);
  const previousCaches = globalThis.caches;
  globalThis.caches = memoryCaches() as unknown as CacheStorage;
  try {
    await packStaticSite(destination, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const module = await loader.load(core.href, WebAssembly.compileStreaming);
    assert.ok(module);
    assert.equal(await compiled(module), fixture.result);
    assert.equal(server.requests[0], prefix.slice(1) + policy.manifestFile);
    assert.ok(server.requests.every(path => path.startsWith(prefix.slice(1))));
    await cp(destination, join(root, nextPrefix), { recursive: true });
    server.requests.length = 0;
    core.pathname = nextPrefix + core.pathname.slice(prefix.length);
    const warmed = await next.load(core.href, WebAssembly.compileStreaming);
    assert.ok(warmed);
    assert.equal(await compiled(warmed), fixture.result);
    assert.deepEqual(server.requests, [nextPrefix.slice(1) + policy.manifestFile]);
  } finally {
    globalThis.caches = previousCaches;
    next.close();
    loader.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a stalled manifest is bounded and the next open retries its request", async () => {
  const root = await site(), server = await serve(root, undefined, "stall");
  const loader = createPackedCoreLoaderV1({ ...quick, stallMs: 200 });
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    await assert.rejects(loader.load(server.core, WebAssembly.compileStreaming), { code: "network" });
    const opened = await loader.load(server.core, WebAssembly.compileStreaming);
    assert.equal(await compiled(opened!), fixture.result);
    assert.equal(server.requests.filter(path => path === policy.manifestFile).length, 2);
    assert.deepEqual(server.abandoned, [policy.manifestFile]);
  } finally {
    loader.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("the embedded loader compiles packed cores once, serves the second visit from the cache and drops old versions", async () => {
  const root = await site(), server = await serve(root), caches = memoryCaches(), events: PackedDeferredLoadEvent[] = [];
  const listener = observed(new BroadcastChannel(testChannel));
  listener.onmessage = (event) => void events.push(event.data);
  Object.assign(globalThis, { caches });
  try {
    const create = evaluateGeneratedSourceV1(createPackedCoreLoaderV1.toString(), "createPackedCoreLoaderV1") as typeof createPackedCoreLoaderV1;
    const plain = create(quick, testScope);
    assert.equal(await plain.load(server.core, (response) => WebAssembly.compileStreaming(response)), null);
    plain.close();
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    await caches.open(policy.cachePrefix + "old");
    const first = create(quick, testScope), compile = (response: Response) => WebAssembly.compileStreaming(response);
    assert.equal(await compiled((await first.load(server.core, compile))!), fixture.result);
    assert.equal(await first.load(server.core.replace("answer.core.wasm", "answer.core2.wasm"), compile), null);
    await settle();
    assert.equal(events[0]!.stage, "loading");
    assert.equal(events.at(-1)!.stage, "ready");
    const packedReady = events.filter((event) => event.file === fixture.core && event.stage === "ready" && event.unpackedBytes > 0).at(-1)!;
    assert.equal(packedReady.loadedBytes, packedReady.totalBytes);
    assert.equal(packedReady.unpackedBytes, paddedModule().length);
    assert.ok(events.some((event) => event.file.endsWith("answer.core2.wasm") && event.stage === "ready"));
    assert.ok(events.some((event) => event.stage === "preparing"));
    assert.equal((await caches.keys()).length, 1);
    assert.ok(!caches.stores.has(policy.cachePrefix + "old"));
    server.requests.length = 0;
    const second = create(quick, testScope);
    assert.equal(await compiled((await second.load(server.core, compile))!), fixture.result);
    assert.deepEqual(server.requests, [policy.manifestFile]);
    first.close();
    second.close();
  } finally {
    Reflect.deleteProperty(globalThis, "caches");
    listener.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("missing, damaged and truncated parts and a cancel end with their own code and event", async () => {
  for (const fault of [...fixture.faults, { damage: "none", code: "cancelled" }]) {
    const root = await site(), server = await serve(root), events: PackedDeferredLoadEvent[] = [];
    const listener = observed(new BroadcastChannel(testChannel));
    listener.onmessage = (event) => { events.push(event.data); if (fault.code === "cancelled" && event.data.kind === "deferred-load") listener.postMessage({ kind: "deferred-load-command", operationId: event.data.operationId, attempt: event.data.attempt, action: "cancel" }); else if (fault.code === "incomplete" && event.data.stage === "paused") listener.postMessage({ kind: "deferred-load-command", operationId: event.data.operationId, attempt: event.data.attempt, action: "cancel" }); };
    const loader = createPackedCoreLoaderV1(quick, testScope);
    try {
      await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
      const part = join(root, fixture.core + ".gz.001"), bytes = await readFile(part);
      if (fault.damage === "missing") await rm(part);
      if (fault.damage === "flipped") { bytes[0] = bytes[0]! ^ 1; await writeFile(part, bytes); }
      if (fault.damage === "truncated") await writeFile(part, bytes.subarray(1));
      const compile = async (response: Response) => { if (fault.code === "cancelled") await settle(); return WebAssembly.compileStreaming(response); };
      await assert.rejects(loader.load(server.core, compile), { code: fault.code === "incomplete" ? "cancelled" : fault.code });
      await settle();
      if (fault.code === "incomplete") assert.ok(events.some(event => event.stage === "paused" && event.code === "incomplete"));
      assert.equal(events.at(-1)!.stage, ["cancelled", "incomplete"].includes(fault.code) ? "cancelled" : "failed");
      if (!["cancelled", "incomplete"].includes(fault.code)) assert.equal(events.at(-1)!.code, fault.code);
    } finally {
      loader.close();
      listener.close();
      await server.close();
      await rm(root, { recursive: true, force: true });
    }
  }
});

test("an unpacked core stops at its declared byte boundary", async () => {
  const root = await site(), server = await serve(root);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const manifestPath = join(root, policy.manifestFile);
    const manifest = JSON.parse(await readFile(manifestPath, "utf8"));
    const entry = manifest.files[0];
    const parts = await Promise.all(entry.parts.map((part: { path: string }) => readFile(join(root, part.path))));
    const unpackedBytes = gunzipSync(Buffer.concat(parts)).length;
    assert.equal(unpackedBytes, entry.bytes);
    for (const { lengthDelta, code } of fixture.unpackedSizeCases) {
      const expectedBytes = unpackedBytes + lengthDelta;
      await writeFile(manifestPath, JSON.stringify({ ...manifest, files: [{ ...entry, bytes: expectedBytes }] }));
      const loader = createPackedCoreLoaderV1(quick);
      let received = 0, collected = false;
      try {
        await assert.rejects(loader.load(server.core, async response => {
          const reader = response.body!.getReader();
          for (let read = await reader.read(); !read.done; read = await reader.read()) received += read.value.byteLength;
          return received;
        }, async () => { collected = true; return 0; }), { code });
        assert(received <= expectedBytes, `forwarded ${received} bytes for a ${expectedBytes}-byte core`);
        assert.equal(collected, false);
      } finally { loader.close(); }
    }
  } finally {
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a connection broken inside a part continues at that byte and keeps the finished parts", async () => {
  const root = await site(), part = `${fixture.core}.gz.00${fixture.resume.brokenPart}`, server = await serve(root, part), caches = memoryCaches();
  Object.assign(globalThis, { caches });
  const loader = createPackedCoreLoaderV1({ ...quick, parallelParts: fixture.resume.parallelParts }, testScope);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    assert.equal(await compiled((await loader.load(server.core, (response) => WebAssembly.compileStreaming(response)))!), fixture.result);
    assert.deepEqual(server.ranges, [`${part} ${fixture.resume.deliveredBytes}`]);
    const parts = server.requests.filter((path) => path.includes(".gz."));
    assert.equal(parts.filter((path) => path === part).length, 2);
    assert.equal(parts.length, new Set(parts).size + 1);
  } finally {
    Reflect.deleteProperty(globalThis, "caches");
    loader.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a host refusing a resume restarts only the interrupted part", async () => {
  const root = await site(), part = `${fixture.core}.gz.00${fixture.resume.brokenPart}`;
  const server = await serve(root, part, 0, fixture.rangeRefusal.status);
  const loader = createPackedCoreLoaderV1(quick, testScope);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    assert.equal(await compiled((await loader.load(server.core, (response) => WebAssembly.compileStreaming(response)))!), fixture.result);
    assert.deepEqual(server.ranges, [`${part} ${fixture.resume.deliveredBytes}`]);
    const requests = server.requests.filter((path) => path.includes(".gz."));
    assert.equal(requests.filter((path) => path === part).length, fixture.rangeRefusal.partRequests);
    assert.equal(requests.length - new Set(requests).size, fixture.rangeRefusal.partRequests - 1);
  } finally {
    loader.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a failing cache falls back to the network for a valid packed core", async () => {
  const root = await site(), server = await serve(root);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const create = evaluateGeneratedSourceV1(createPackedCoreLoaderV1.toString(), "createPackedCoreLoaderV1") as typeof createPackedCoreLoaderV1;
    for (const fault of fixture.cacheFaults) {
      const loader = create(quick, testScope);
      let refusals = 0;
      const refuse = () => { refusals += 1; return Promise.reject(new Error("Cache Storage unavailable")); };
      server.requests.length = 0;
      const throwing = () => { refusals += 1; throw new Error("Cache Storage unavailable"); };
      const cache = { ...memoryCaches(), open: fault === "open-reject" ? refuse : fault === "open-throw" ? throwing : async () => ({
        match: fault === "match" ? refuse : fault === "match-throw" ? throwing : async () => fault === "read"
          ? new Response(new ReadableStream({ start: (stream) => stream.error(new Error("Cache entry unavailable")) }))
          : fault === "read-throw" ? { arrayBuffer: throwing } : new Response("short"),
        delete: refuse,
        put: fault === "put-throw" ? throwing : refuse,
      }) };
      Object.defineProperty(globalThis, "caches", { configurable: true, ...(fault === "global-throw" ? { get: throwing } : { writable: true, value: cache }) });
      try {
        const module = await loader.load(server.core, async (response) => { const bytes = new Uint8Array(await response.arrayBuffer()); assert.deepEqual(bytes, new Uint8Array(paddedModule()), fault); return WebAssembly.compile(bytes); });
        assert.equal(await compiled(module!), fixture.result, fault);
        assert.ok(server.requests.some((path) => path.includes(".gz.")), fault);
        if (["open-reject", "open-throw", "global-throw", "match-throw", "read-throw", "put-throw"].includes(fault)) { await settle(); assert.ok(refusals > 0, fault + " was not exercised"); }
      } finally { loader.close(); }
    }
    const manifest = JSON.parse(await readFile(join(root, policy.manifestFile), "utf8"));
    const part = join(root, manifest.files[0].parts[0].path), bytes = await readFile(part); bytes[0] ^= 1; await writeFile(part, bytes);
    Object.defineProperty(globalThis, "caches", { configurable: true, writable: true, value: { ...memoryCaches(), open: () => Promise.reject(new Error("Cache Storage unavailable")) } });
    const loader = create(quick, testScope);
    try { await assert.rejects(loader.load(server.core, (response) => WebAssembly.compileStreaming(response)), { code: "corrupt" }); } finally { loader.close(); }
  } finally {
    Reflect.deleteProperty(globalThis, "caches");
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a temporary manifest failure can be retried in the same realm", async () => {
  const root = await site(), server = await serve(root, undefined, fixture.manifestFailureStatus), loader = createPackedCoreLoaderV1(quick);
  const compile = (response: Response) => WebAssembly.compileStreaming(response);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    await assert.rejects(loader.load(server.core, compile), { code: "network" });
    assert.equal(await compiled((await loader.load(server.core, compile))!), fixture.result);
  } finally {
    loader.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a broken or malformed manifest reports a recoverable failure before any parts load", async () => {
  for (const { response, code, alerts } of fixture.manifestRecovery) {
    const root = await site(), server = await serve(root, undefined, response as "reset" | "invalid-json");
    const loader = createPackedCoreLoaderV1(quick, testScope), channel = observed(new BroadcastChannel(testChannel));
    const events: any[] = []; channel.onmessage = ({ data }) => events.push(data);
    const pages = Object.entries(alerts).map(([language, alert]) => { const dom = new JSDOM(`<!doctype html><html lang="${language}"><body></body></html>`); const stop = watchPackedLoadsV1(dom.window.document, () => {}, testScope); return { dom, alert, stop }; });
    try {
      await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
      const load = loader.load(server.core, (reply) => WebAssembly.compileStreaming(reply));
      const result = Promise.allSettled([load]);
      for (let tries = 0; tries < 100 && !events.some(event => event.stage === (code === "network" ? "paused" : "failed")); tries++) await settle();
      assert.deepEqual(server.requests, [policy.manifestFile]);
      assert.ok(events.some(event => event.stage === (code === "network" ? "paused" : "failed") && event.code === code && event.part === policy.manifestFile));
      for (const { dom, alert } of pages) assert.equal(dom.window.document.querySelector('[role="alert"]')?.textContent, alert);
      if (code === "network") {
        const button = pages[0]!.dom.window.document.querySelector<HTMLButtonElement>('[data-action="retry"]'); assert.ok(button); button.click();
        const outcome = await result; assert.equal(outcome[0]!.status, "fulfilled"); assert.equal(await compiled((outcome[0] as PromiseFulfilledResult<WebAssembly.Module>).value), fixture.result);
      } else {
        const outcome = await result; assert.equal(outcome[0]!.status, "rejected"); assert.equal((outcome[0] as PromiseRejectedResult).reason.code, code);
        for (const { dom } of pages) dom.window.document.querySelector<HTMLButtonElement>('[data-action="dismiss"]')!.click();
        assert.equal(await compiled((await loader.load(server.core, WebAssembly.compileStreaming))!), fixture.result);
      }
      await settle(); for (const { dom } of pages) assert.equal(dom.window.document.querySelector("[data-semio=packed-load]"), null);
    } finally { for (const {dom,stop} of pages) {stop();dom.window.close();} channel.close();loader.close();await server.close();await rm(root,{recursive:true,force:true}); }
  }
});

const browser = (without: readonly string[], preferred: readonly string[] = ["en"]) => {
  const dom = new JSDOM("<!doctype html><body></body>", { runScripts: "outside-only" });
  Object.defineProperty(dom.window.navigator, "languages", { value: preferred, configurable: true });
  dom.window.eval(`(function (without) {
    var has = function (name) { return without.indexOf(name) < 0; };
    window.WebAssembly = { compileStreaming: function () {}, Suspending: has("jspi") ? function () {} : undefined, promising: has("jspi") ? function () {} : undefined };
    if (has("decompression")) window.DecompressionStream = function () {};
    window.Worker = function (url, options) { if (has("moduleWorkers")) options.type; this.terminate = function () {}; };
    Object.defineProperty(window.navigator, "locks", { value: has("locks") ? {} : undefined });
    Object.defineProperty(window, "indexedDB", { get: function () { if (!has("blockedStorage")) throw new Error("blocked"); return has("indexedDB") ? {} : undefined; } });
  })(${JSON.stringify(without)})`);
  return dom.window;
};

test("support is answered by feature: no editors, editing without saving, or everything", () => {
  for (const row of fixture.support) assert.equal(browserSupportV1(browser(row.without) as unknown as Window & typeof globalThis), row.answer, row.without.join());
});

test("a browser that cannot run the editors is told so in its language, else in both, and an able one hears nothing", () => {
  for (const [preferred, expected] of [[["de-CH"], [fixture.unsupported.de]], [["en"], [fixture.unsupported.en]], [["fr"], [fixture.unsupported.en, fixture.unsupported.de]]] as const) {
    const window = browser(["jspi"], preferred);
    window.eval(unsupportedBrowserScriptV1());
    window.eval(unsupportedBrowserScriptV1());
    assert.deepEqual([...window.document.querySelectorAll("[role=alert] p")].map((line) => line.textContent), [...expected]);
  }
  for (const without of [[], ["indexedDB"]]) {
    const window = browser(without);
    window.eval(unsupportedBrowserScriptV1());
    assert.equal(window.document.querySelector("section"), null);
  }
});

test("a stream the engine refuses to compile is collected and compiled whole, a damaged one is not", async () => {
  const root = await site(), server = await serve(root), loader = createPackedCoreLoaderV1(quick, testScope);
  const refuse = async (response: Response) => { await response.body!.cancel(); throw new TypeError("streaming refused"); };
  const whole: number[] = [], collected = (bytes: Uint8Array) => { whole.push(bytes.length); return WebAssembly.compile(bytes as Uint8Array<ArrayBuffer>); };
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    assert.equal(await compiled((await loader.load(server.core, refuse, collected))!), fixture.result);
    assert.deepEqual(whole, [paddedModule().length]);
    await assert.rejects(loader.load(server.core, refuse), { code: "compile" });
    await rm(join(root, fixture.core + ".gz.001"));
    await assert.rejects(loader.load(server.core, (response) => WebAssembly.compileStreaming(response), collected), { code: "missing" });
    assert.equal(whole.length, 1);
  } finally {
    loader.close();
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("the notice names stage, bytes and fault in each language, cancels, retries and leaves when ready", async () => {
  for (const [language, expected] of [...Object.entries(fixture.notice), [undefined, undefined]] as const) {
    const dom = new JSDOM(`<!doctype html><html${language ? ` lang="${language}"` : ""}><body></body></html>`);
    Object.defineProperty(dom.window.navigator, "languages", { value: ["fr"], configurable: true });
    let reloads = 0;
    const commands: unknown[] = [], stop = watchPackedLoadsV1(dom.window.document, () => void (reloads += 1), testScope), worker = observed(new BroadcastChannel(testChannel));
    worker.onmessage = (event) => void commands.push(event.data);
    const event = { kind: "load", file: "a", stage: "loading", loadedBytes: 1e6, totalBytes: 2e6, unpackedBytes: 3e6, sizeBytes: 1e7 };
    const text = (selector: string) => dom.window.document.querySelector(selector)?.textContent;
    try {
      worker.postMessage(event);
      await settle();
      assert.equal(text("strong"), expected?.title ?? `${fixture.notice.en.title} / ${fixture.notice.de.title}`);
      assert.equal(dom.window.document.querySelector("[role=status]")!.textContent, expected?.status ?? `${fixture.notice.en.status} / ${fixture.notice.de.status}`);
      assert.equal(dom.window.document.querySelector("progress")!.value, 4e6);
      dom.window.document.querySelector("button")!.click();
      await settle();
      assert.deepEqual(commands, [{ kind: "cancel" }]);
      worker.postMessage({ ...event, stage: "failed", code: "missing", part: "a.gz.001" });
      await settle();
      assert.equal(text("[role=alert]"), expected?.failed ?? `${fixture.notice.en.failed} / ${fixture.notice.de.failed}`);
      assert.equal(text("button"), expected?.retry ?? `${fixture.notice.en.retry} / ${fixture.notice.de.retry}`);
      dom.window.document.querySelector("button")!.click();
      assert.equal(reloads, 1);
      worker.postMessage({ ...event, stage: "ready" });
      await settle();
      assert.equal(dom.window.document.querySelector("section"), null);
    } finally {
      stop();
      worker.close();
    }
  }
});

test("cancelling one page does not stop another page's packed load", async () => {
  const root = await site(), server = await serve(root);
  const pages = fixture.scopes.map(() => new JSDOM("<!doctype html><body></body>"));
  const stops = pages.map((page, index) => watchPackedLoadsV1(page.window.document, () => {}, fixture.scopes[index]!));
  const loaders = fixture.scopes.map((scope) => createPackedCoreLoaderV1(quick, scope));
  let release!: () => void;
  const gate = new Promise<void>((resolve) => { release = resolve; });
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const loads = loaders.map((loader) => loader.load(server.core, async (response) => { await gate; return WebAssembly.compileStreaming(response); }));
    const settled = Promise.allSettled(loads);
    for (let tries = 0; tries < 100 && pages.some((page) => !page.window.document.querySelector("button")); tries++) await settle();
    assert.ok(pages.every((page) => page.window.document.querySelector("button")));
    pages[0]!.window.document.querySelector<HTMLButtonElement>('[data-action="cancel"]')!.click();
    await settle();
    release();
    const results = await settled;
    assert.equal(results[0]!.status, "rejected");
    assert.equal((results[0] as PromiseRejectedResult).reason.code, "cancelled");
    assert.equal(results[1]!.status, "fulfilled");
    assert.equal(await compiled((results[1] as PromiseFulfilledResult<WebAssembly.Module>).value), fixture.result);
  } finally {
    release();
    loaders.forEach((loader) => loader.close());
    stops.forEach((stop) => stop());
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("cancel interrupts a load waiting for another page's cache lock", async () => {
  const root = await site(), server = await serve(root), events: PackedDeferredLoadEvent[] = [];
  const channel = observed(new BroadcastChannel(testChannel)), loader = createPackedCoreLoaderV1(quick, testScope);
  const original = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  let waiting = false, started = false, release!: () => void;
  const held = new Promise<void>((resolve) => { release = resolve; });
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { locks: { request: async (_name: string, options: { signal: AbortSignal }, run: () => Promise<WebAssembly.Module>) => {
    waiting = true;
    await Promise.race([held, new Promise((_, reject) => options.signal.addEventListener("abort", () => reject(new DOMException("Aborted", "AbortError")), { once: true }))]);
    started = true;
    return run();
  } } } });
  channel.onmessage = (event) => events.push(event.data);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const load = loader.load(server.core, (response) => WebAssembly.compileStreaming(response));
    const result = Promise.allSettled([load]);
    for (let tries = 0; tries < 100 && !waiting; tries++) await settle();
    assert.equal(waiting, true);
    await cancelCurrent(channel);
    const outcome = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 1000))]);
    assert.ok(outcome);
    assert.equal(outcome[0]!.status, "rejected");
    assert.equal((outcome[0] as PromiseRejectedResult).reason.code, "cancelled");
    await settle();
    assert.equal(events.at(-1)!.stage, "cancelled");
    assert.equal(started, false);
  } finally {
    release();
    loader.close();
    channel.close();
    if (original) Object.defineProperty(globalThis, "navigator", original); else Reflect.deleteProperty(globalThis, "navigator");
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});


test("cancel interrupts manifest, cache and compilation waits without delaying another manifest user", async () => {
  const root = await site(), server = await serve(root, undefined, "stall"), channel = observed(new BroadcastChannel(testChannel));
  const loader = createPackedCoreLoaderV1({ ...quick, stallMs: 2000 }, testScope);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const first = loader.load(server.core, WebAssembly.compileStreaming);
    const result = Promise.allSettled([first]);
    for (let tries = 0; tries < 100 && !server.requests.length; tries++) await settle();
    await cancelCurrent(channel);
    const cancelled = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 300))]);
    assert.ok(cancelled);
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
    const retry = ({data}: MessageEvent) => { if (data?.kind === "deferred-load" && data.stage === "paused") channel.postMessage({kind:"deferred-load-command", operationId:data.operationId, attempt:data.attempt, action:"retry"}); };
    channel.addEventListener("message", retry);
    assert.equal(await compiled((await loader.load(server.core, WebAssembly.compileStreaming))!), fixture.result);
    channel.removeEventListener("message", retry);
    assert.equal(server.requests.filter(path => path === policy.manifestFile).length, 2);
    for (const phase of fixture.startupWaits) {
      const never = () => new Promise<any>(() => {});
      const caches = memoryCaches();
      Object.assign(globalThis, { caches: phase === "open" ? { ...caches, open: never } : {
        ...caches,
        keys: phase === "prune" ? never : caches.keys,
        open: async (name: string) => {
          const cache = await caches.open(name);
          return { ...cache, match: phase === "match" ? never : phase === "read" ? async () => new Response(new ReadableStream({ pull: never })) : cache.match, put: phase === "put" ? never : cache.put };
        },
      } });
      const instance = createPackedCoreLoaderV1({ ...quick, stallMs: 100 }, testScope);
      try {
        const load = instance.load(server.core, phase === "compile" ? never : WebAssembly.compileStreaming);
        const outcome = Promise.allSettled([load]);
        if (phase === "compile") {
          await settle(); await cancelCurrent(channel);
        }
        const completed = await Promise.race([outcome, new Promise<null>((resolve) => setTimeout(() => resolve(null), 1500))]);
        assert.ok(completed, phase);
        if (phase === "compile") assert.equal((completed[0] as PromiseRejectedResult).reason.code, "cancelled");
        else assert.equal(await compiled((completed[0] as PromiseFulfilledResult<WebAssembly.Module>).value), fixture.result, phase);
      } finally { instance.close(); }
    }
  } finally {
    Reflect.deleteProperty(globalThis, "caches"); loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true });
  }
});


test("cancel interrupts pending optional cache reads", async () => {
  const root = await site(), server = await serve(root), channel = observed(new BroadcastChannel(testChannel));
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    for (const phase of fixture.startupWaits.filter((name) => ["open", "match", "read"].includes(name))) {
      let entered!: () => void;
      const started = new Promise<void>((resolve) => { entered = resolve; });
      const never = () => { entered(); return new Promise<any>(() => {}); };
      const caches = memoryCaches();
      Object.assign(globalThis, { caches: { ...caches, open: phase === "open" ? never : async (name: string) => {
        const cache = await caches.open(name);
        return { ...cache, match: phase === "match" ? never : async () => new Response(new ReadableStream({ pull: never })) };
      } } });
      const loader = createPackedCoreLoaderV1({ ...quick, stallMs: 2000 }, testScope);
      try {
        const result = Promise.allSettled([loader.load(server.core, WebAssembly.compileStreaming)]);
        await started;
        await cancelCurrent(channel);
        const cancelled = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 300))]);
        assert.ok(cancelled, phase);
        assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled", phase);
      } finally { loader.close(); }
    }
  } finally { Reflect.deleteProperty(globalThis, "caches"); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("cancel interrupts the collected compiler fallback", async () => {
  const root = await site(), server = await serve(root), channel = observed(new BroadcastChannel(testChannel)), loader = createPackedCoreLoaderV1(quick, testScope);
  let entered!: () => void;
  const started = new Promise<void>((resolve) => { entered = resolve; });
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const result = Promise.allSettled([loader.load(server.core, async (response) => { await response.body!.cancel(); throw new Error("unsupported"); }, () => { entered(); return new Promise<WebAssembly.Module>(() => {}); })]);
    await started;
    await cancelCurrent(channel);
    const cancelled = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 300))]);
    assert.ok(cancelled);
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
  } finally { loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("late compiler work cannot publish progress after cancellation", async () => {
  const root = await site(), server = await serve(root), events: PackedDeferredLoadEvent[] = [], channel = observed(new BroadcastChannel(testChannel)), loader = createPackedCoreLoaderV1(quick, testScope);
  let entered!: () => void, release!: () => void;
  const started = new Promise<void>((resolve) => { entered = resolve; }), gate = new Promise<void>((resolve) => { release = resolve; });
  channel.onmessage = (event) => events.push(event.data);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const result = Promise.allSettled([loader.load(server.core, async (response) => { entered(); await gate; return WebAssembly.compileStreaming(response); })]);
    await started; await cancelCurrent(channel);
    const cancelled = await result;
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
    await settle(); release(); await settle();
    assert.equal(events.at(-1)?.stage, "cancelled");
  } finally { release(); loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("the compilation owner can cancel its packed load", async () => {
  const root = await site(), server = await serve(root), loader = createPackedCoreLoaderV1(quick, testScope), controller = new AbortController();
  let entered!: () => void;
  const started = new Promise<void>(resolve => { entered = resolve; });
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const result = Promise.allSettled([loader.load(server.core, async () => { entered(); return new Promise<WebAssembly.Module>(() => {}); }, undefined, controller.signal)]);
    await started;
    controller.abort();
    const cancelled = await Promise.race([result, new Promise<null>(resolve => setTimeout(() => resolve(null), 300))]);
    assert.ok(cancelled);
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
  } finally { loader.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("deferred load resumes only its current attempt and preserves verified parts", async () => {
  const { loadDeferredPackedCoreV1 } = await import("../🔁️deferred/🟦️.ts");
  const root = await site(), server = await serve(root), caches = memoryCaches(), scope = crypto.randomUUID();
  Object.assign(globalThis, { caches });
  const loader = createPackedCoreLoaderV1({ ...quick, parallelParts: 1 }, scope), channel = new BroadcastChannel(policy.channel + ":" + scope), events: any[] = [];
  const next = async (predicate: (event: any) => boolean) => { while (!events.some(predicate)) await settle(); return events.find(predicate); };
  channel.onmessage = event => events.push(event.data);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const manifest = JSON.parse(await readFile(join(root, policy.manifestFile), "utf8"));
    const [first, missing] = manifest.files[0].parts;
    await rename(join(root, missing.path), join(root, missing.path + ".held"));
    const result = loadDeferredPackedCoreV1(loader, policy.channel + ":" + scope, server.core, (response: Response) => WebAssembly.compileStreaming(response));
    const paused = await next(event => event.kind === "deferred-load" && event.stage === "paused");
    assert.equal(paused.code, "missing");
    channel.postMessage({ kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt + 1, action: "retry" });
    await settle();
    assert.equal(events.filter(event => event.kind === "deferred-load" && event.stage === "paused").length, 1);
    await rename(join(root, missing.path + ".held"), join(root, missing.path));
    channel.postMessage({ kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt, action: "retry" });
    assert.equal(await compiled((await result)!), fixture.result);
    await next(event => event.kind === "deferred-load" && event.stage === "ready");
    assert.equal(server.requests.filter(path => path === first.path).length, 1);
    assert.ok(events.every(event => event.kind !== "load"));
    const ajv = new Ajv({ strict: false }); ajv.addSchema(schema);
    const valid = ajv.getSchema(schema.$id + "#/$defs/PackedDeferredLoadEvent")!;
    for (const event of events) assert.ok(valid(event), ajv.errorsText(valid.errors));
  } finally { Reflect.deleteProperty(globalThis, "caches"); loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("deferred cancellation settles a paused load and bootstrap still fails", async () => {
  const { loadDeferredPackedCoreV1 } = await import("../🔁️deferred/🟦️.ts");
  const root = await site(), server = await serve(root), scope = crypto.randomUUID(), loader = createPackedCoreLoaderV1(quick, scope), channel = new BroadcastChannel(policy.channel + ":" + scope), events: any[] = [];
  channel.onmessage = event => events.push(event.data);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const manifest = JSON.parse(await readFile(join(root, policy.manifestFile), "utf8"));
    await rm(join(root, manifest.files[0].parts[0].path));
    await assert.rejects(loader.load(server.core, (response) => WebAssembly.compileStreaming(response)), { code: "missing" });
    const result = loadDeferredPackedCoreV1(loader, policy.channel + ":" + scope, server.core, (response: Response) => WebAssembly.compileStreaming(response));
    const outcome = result.then(() => null, error => error);
    while (!events.some(event => event.kind === "deferred-load" && event.stage === "paused")) await settle();
    const paused = events.find(event => event.kind === "deferred-load" && event.stage === "paused");
    channel.postMessage({ kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt, action: "cancel" });
    assert.equal((await outcome).code, "cancelled");
    await settle();
    assert.equal(events.filter(event => event.kind === "deferred-load").at(-1).stage, "cancelled");
  } finally { loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("deferred load stops on owner retirement and does not retry fatal compiler errors", async () => {
  const { loadDeferredPackedCoreV1 } = await import("../🔁️deferred/🟦️.ts");
  const root = await site(), server = await serve(root), scope = crypto.randomUUID(), loader = createPackedCoreLoaderV1(quick, scope), channel = new BroadcastChannel(policy.channel + ":" + scope), events: any[] = [], owner = new AbortController();
  channel.onmessage = event => events.push(event.data);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const manifest = JSON.parse(await readFile(join(root, policy.manifestFile), "utf8")), part = manifest.files[0].parts[0].path;
    await rename(join(root, part), join(root, part + ".held"));
    const result = loadDeferredPackedCoreV1(loader, policy.channel + ":" + scope, server.core, (response: Response) => WebAssembly.compileStreaming(response), undefined, owner.signal);
    const outcome = result.then(() => null, error => error);
    while (!events.some(event => event.stage === "paused")) await settle();
    owner.abort();
    assert.equal((await outcome).code, "cancelled");
    await rename(join(root, part + ".held"), join(root, part));
    const failure = await loadDeferredPackedCoreV1(loader, policy.channel + ":" + scope, server.core, async () => { throw new Error("compiler fault"); }).then(() => null, error => error);
    assert.equal(failure.code, "compile");
    await settle();
    assert.ok(events.some(event => event.stage === "failed" && event.code === "compile"));
  } finally { loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("generated worker resumes the same deferred activation", async () => {
  const { Worker } = await import("node:worker_threads"), { pathToFileURL } = await import("node:url"), { shardWorkerSource } = await import("../../../🏗️materialization/🧵️shard-worker-source/🟦️.ts");
  const root = await site(), server = await serve(root), scope = crypto.randomUUID();
  await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
  const manifest = JSON.parse(await readFile(join(root, policy.manifestFile), "utf8")), missing = manifest.files[0].parts[0].path;
  await rename(join(root, missing), join(root, missing + ".held"));
  const bridge = join(root, "bridge.mjs");
  await writeFile(bridge, `export async function createActorApi(id, generation, acquire, clock, core) { await core(${JSON.stringify(server.core)}); const { admission } = acquire(); return { originalSource: admission, closeOriginal: async () => ({ ...admission, sourceClosed: true }) }; }`);
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js", source = shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));
  const prefix = `const {parentPort}=require("node:worker_threads"); const channels=[]; globalThis.BroadcastChannel=class {constructor(name){this.name=name;channels.push(this)} postMessage(data){parentPort.postMessage({kind:"broadcast",name:this.name,data})} close(){channels.splice(channels.indexOf(this),1)}}; parentPort.on("message",m=>{if(m.kind==="broadcast")for(const c of channels)if(c.name===m.name)c.onmessage?.({data:m.data})}); const self={name:${JSON.stringify("semio-packed:" + scope)},location:{href:${JSON.stringify(new URL("/worker.js",server.core).href)}},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on("message",data=>callback({data}))}; WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n`;
  const worker = new Worker(prefix + source, { eval: true }), messages: any[] = [];
  const dom = new JSDOM("<!doctype html><html lang=\"en\"><body></body></html>"), relay = new BroadcastChannel(policy.channel + ":" + scope), stop = watchPackedLoadsV1(dom.window.document, () => { throw new Error("unexpected reload"); }, scope);
  worker.on("message", message => { messages.push(message); if (message.kind === "broadcast") relay.postMessage(message.data); });
  const next = async (predicate: (message: any) => boolean) => { while (!messages.some(predicate)) await settle(); return messages.find(predicate); };
  try {
    worker.postMessage({ kind: "activate", requestId: "owned", actorId: "owned", activationGeneration: 1n, recovery: "deferred", moduleUrl: pathToFileURL(bridge).href, originalAdmission: { operation: 1n, generation: 1n }, assets: [] });
    const paused = (await next(message => message.kind === "broadcast" && message.data?.stage === "paused")).data;
    assert.equal(paused.code, "missing");
    worker.postMessage({ kind: "broadcast", name: policy.channel + ":" + scope, data: { kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt, action: "retry", extra: true } });
    await settle();
    assert.ok(!messages.some(message => message.kind === "result" && message.requestId === "owned"));
    await rename(join(root, missing + ".held"), join(root, missing));
    worker.postMessage({ kind: "broadcast", name: policy.channel + ":" + scope, data: { kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt, action: "retry" } });
    const result = await next(message => message.kind === "result" && message.requestId === "owned");
    assert.equal(result.ok, true, result.error);
    assert.ok(messages.some(message => message.kind === "broadcast" && message.data?.stage === "ready" && message.data.operationId === paused.operationId));
    worker.postMessage({ kind: "dispose", actorId: "owned", activationGeneration: 1n });
    await next(message => message.kind === "original-source-close" && message.actorId === "owned");
    const damaged = await readFile(join(root, missing)); damaged[0] ^= 1; await writeFile(join(root, missing), damaged);
    worker.postMessage({ kind: "activate", requestId: "fatal", actorId: "fatal", activationGeneration: 2n, recovery: "deferred", moduleUrl: pathToFileURL(bridge).href, originalAdmission: { operation: 2n, generation: 2n }, assets: [] });
    const fatal = (await next(message => message.kind === "broadcast" && message.data?.stage === "failed")).data;
    assert.equal(fatal.code, "corrupt");
    const ajv = new Ajv({ strict: false }); ajv.addSchema(schema);
    const valid = ajv.getSchema(schema.$id + "#/$defs/PackedDeferredLoadEvent")!;
    assert.ok(valid(fatal), ajv.errorsText(valid.errors));
    while (!dom.window.document.querySelector("[data-action=dismiss]")) await settle();
    assert.ok(dom.window.document.querySelector("[data-action=dismiss]"));
  } finally { stop(); relay.close(); dom.window.close(); await worker.terminate(); await server.close(); await rm(root, { recursive: true, force: true }); }
}, 15000);
