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
import { createPackedCoreLoaderV1, type PackedLoadEvent } from "../📥️loader/🟦️.ts";
import { browserSupportV1, unsupportedBrowserScriptV1, watchPackedLoadsV1 } from "../🪟️notice/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const quick = { ...policy, retryDelayMs: 1 };
const testScope = fixture.scopes[0]!;
const testChannel = policy.channel + ":" + testScope;
const settle = () => new Promise((resolve) => setTimeout(resolve, 30));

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
  const root = await site(), server = await serve(root), caches = memoryCaches(), events: PackedLoadEvent[] = [];
  const listener = new BroadcastChannel(testChannel);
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
    assert.equal(events.at(-1)!.loadedBytes, events.at(-1)!.totalBytes);
    assert.equal(events.at(-1)!.unpackedBytes, paddedModule().length);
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
    const root = await site(), server = await serve(root), events: PackedLoadEvent[] = [];
    const listener = new BroadcastChannel(testChannel);
    listener.onmessage = (event) => { events.push(event.data); if (fault.code === "cancelled" && event.data.kind === "load") listener.postMessage({ kind: "cancel" }); };
    const loader = createPackedCoreLoaderV1(quick, testScope);
    try {
      await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
      const part = join(root, fixture.core + ".gz.001"), bytes = await readFile(part);
      if (fault.damage === "missing") await rm(part);
      if (fault.damage === "flipped") { bytes[0] = bytes[0]! ^ 1; await writeFile(part, bytes); }
      if (fault.damage === "truncated") await writeFile(part, bytes.subarray(1));
      const compile = async (response: Response) => { if (fault.code === "cancelled") await settle(); return WebAssembly.compileStreaming(response); };
      await assert.rejects(loader.load(server.core, compile), { code: fault.code });
      await settle();
      assert.equal(events.at(-1)!.stage, fault.code === "cancelled" ? "cancelled" : "failed");
      assert.equal(events.at(-1)!.code, fault.code);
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
      const refuse = () => Promise.reject(new Error("Cache Storage unavailable"));
      server.requests.length = 0;
      Object.assign(globalThis, { caches: { ...memoryCaches(), open: async () => ({
        match: fault === "match" ? refuse : async () => fault === "read"
          ? new Response(new ReadableStream({ start: (stream) => stream.error(new Error("Cache entry unavailable")) }))
          : new Response("short"),
        delete: refuse,
        put: refuse,
      }) } });
      try {
        const module = await loader.load(server.core, (response) => WebAssembly.compileStreaming(response));
        assert.equal(await compiled(module!), fixture.result, fault);
        assert.ok(server.requests.some((path) => path.includes(".gz.")), fault);
      } finally { loader.close(); }
    }
  } finally {
    Reflect.deleteProperty(globalThis, "caches");
    await server.close();
    await rm(root, { recursive: true, force: true });
  }
});

test("a temporary manifest failure can be retried in the same realm", async () => {
  const root = await site(), server = await serve(root, undefined, fixture.manifestFailureStatus), loader = createPackedCoreLoaderV1(quick, testScope);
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
    const loader = createPackedCoreLoaderV1(quick, testScope);
    const channel = new BroadcastChannel(testChannel);
    const events: PackedLoadEvent[] = [];
    channel.onmessage = ({ data }) => events.push(data);
    let retries = 0;
    const pages = Object.entries(alerts).map(([language, alert]) => {
      const dom = new JSDOM(`<!doctype html><html lang="${language}"><body></body></html>`);
      const stop = watchPackedLoadsV1(dom.window.document, () => { retries++; }, testScope);
      return { dom, alert, stop, language: language as keyof typeof fixture.notice };
    });
    const compile = (reply: Response) => WebAssembly.compileStreaming(reply);
    try {
      await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
      await assert.rejects(loader.load(server.core, compile), { code, part: policy.manifestFile });
      await settle();
      assert.deepEqual(server.requests, [policy.manifestFile]);
      assert.deepEqual(events, [{
        kind: "load", file: fixture.core, stage: "failed", code, part: policy.manifestFile,
        loadedBytes: 0, totalBytes: 0, unpackedBytes: 0, sizeBytes: 0,
      }]);
      for (const { dom, alert, language } of pages) {
        const document = dom.window.document;
        assert.equal(document.querySelector('[role="alert"]')?.textContent, alert);
        const button = document.querySelector("button");
        assert.ok(button);
        assert.equal(button.textContent, fixture.notice[language].retry);
        button.click();
      }
      assert.equal(retries, pages.length);
      assert.equal(await compiled((await loader.load(server.core, compile))!), fixture.result);
      await settle();
      for (const { dom } of pages) assert.equal(dom.window.document.querySelector("[data-semio=packed-load]"), null);
    } finally {
      for (const { dom, stop } of pages) {
        stop();
        dom.window.close();
      }
      channel.close();
      loader.close();
      await server.close();
      await rm(root, { recursive: true, force: true });
    }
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
    const commands: unknown[] = [], stop = watchPackedLoadsV1(dom.window.document, () => void (reloads += 1), testScope), worker = new BroadcastChannel(testChannel);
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
    pages[0]!.window.document.querySelector("button")!.click();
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
  const root = await site(), server = await serve(root), events: PackedLoadEvent[] = [];
  const channel = new BroadcastChannel(testChannel), loader = createPackedCoreLoaderV1(quick, testScope);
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
    channel.postMessage({ kind: "cancel" });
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
  const root = await site(), server = await serve(root, undefined, "stall"), channel = new BroadcastChannel(testChannel);
  const loader = createPackedCoreLoaderV1({ ...quick, stallMs: 2000 }, testScope);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const first = loader.load(server.core, WebAssembly.compileStreaming);
    const result = Promise.allSettled([first]);
    for (let tries = 0; tries < 100 && !server.requests.length; tries++) await settle();
    channel.postMessage({ kind: "cancel" });
    const cancelled = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 300))]);
    assert.ok(cancelled);
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
    await assert.rejects(loader.load(server.core, WebAssembly.compileStreaming), { code: "network" });
    assert.equal(await compiled((await loader.load(server.core, WebAssembly.compileStreaming))!), fixture.result);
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
          await settle(); channel.postMessage({ kind: "cancel" });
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
  const root = await site(), server = await serve(root), channel = new BroadcastChannel(testChannel);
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
        channel.postMessage({ kind: "cancel" });
        const cancelled = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 300))]);
        assert.ok(cancelled, phase);
        assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled", phase);
      } finally { loader.close(); }
    }
  } finally { Reflect.deleteProperty(globalThis, "caches"); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("cancel interrupts the collected compiler fallback", async () => {
  const root = await site(), server = await serve(root), channel = new BroadcastChannel(testChannel), loader = createPackedCoreLoaderV1(quick, testScope);
  let entered!: () => void;
  const started = new Promise<void>((resolve) => { entered = resolve; });
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const result = Promise.allSettled([loader.load(server.core, async (response) => { await response.body!.cancel(); throw new Error("unsupported"); }, () => { entered(); return new Promise<WebAssembly.Module>(() => {}); })]);
    await started;
    channel.postMessage({ kind: "cancel" });
    const cancelled = await Promise.race([result, new Promise<null>((resolve) => setTimeout(() => resolve(null), 300))]);
    assert.ok(cancelled);
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
  } finally { loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});


test("late compiler work cannot publish progress after cancellation", async () => {
  const root = await site(), server = await serve(root), events: PackedLoadEvent[] = [], channel = new BroadcastChannel(testChannel), loader = createPackedCoreLoaderV1(quick, testScope);
  let entered!: () => void, release!: () => void;
  const started = new Promise<void>((resolve) => { entered = resolve; }), gate = new Promise<void>((resolve) => { release = resolve; });
  channel.onmessage = (event) => events.push(event.data);
  try {
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const result = Promise.allSettled([loader.load(server.core, async (response) => { entered(); await gate; return WebAssembly.compileStreaming(response); })]);
    await started; channel.postMessage({ kind: "cancel" });
    const cancelled = await result;
    assert.equal((cancelled[0] as PromiseRejectedResult).reason.code, "cancelled");
    await settle(); release(); await settle();
    assert.equal(events.at(-1)?.stage, "cancelled");
  } finally { release(); loader.close(); channel.close(); await server.close(); await rm(root, { recursive: true, force: true }); }
});
