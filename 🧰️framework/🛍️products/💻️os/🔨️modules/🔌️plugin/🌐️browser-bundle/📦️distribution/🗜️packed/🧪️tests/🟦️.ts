import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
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

async function serve(root: string, broken?: string) {
  const requests: string[] = [], ranges: string[] = [];
  let breaks = broken ? 1 : 0;
  const server = createServer(async (request, response) => {
    const path = decodeURIComponent(new URL(request.url!, "http://host").pathname).slice(1);
    requests.push(path);
    const bytes = await readFile(join(root, path)).catch(() => undefined);
    if (!bytes) response.writeHead(404, { "Content-Type": "text/html" }).end();
    else {
      const type = path.endsWith(".json") ? "application/json" : path.endsWith(".wasm") ? "application/wasm" : "application/octet-stream";
      const from = Number(/^bytes=(\d+)-$/u.exec(request.headers.range ?? "")?.[1] ?? 0);
      if (from) ranges.push(path + " " + from);
      response.writeHead(from ? 206 : 200, { "Content-Type": type, "Content-Length": bytes.length - from, ...(from ? { "Content-Range": `bytes ${from}-${bytes.length - 1}/${bytes.length}` } : {}) });
      if (path === broken && breaks-- > 0) response.write(bytes.subarray(0, fixture.resume.deliveredBytes), () => void setTimeout(() => response.socket!.destroy(), 50));
      else response.end(bytes.subarray(from));
    }
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const address = server.address() as { port: number };
  const core = `http://127.0.0.1:${address.port}/${fixture.core.split("/").map(encodeURIComponent).join("/")}?h=1`;
  return { requests, ranges, core, close: async () => { server.close(); server.closeAllConnections(); await once(server, "close"); } };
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

test("the embedded loader compiles packed cores once, serves the second visit from the cache and drops old versions", async () => {
  const root = await site(), server = await serve(root), caches = memoryCaches(), events: PackedLoadEvent[] = [];
  const listener = new BroadcastChannel(policy.channel);
  listener.onmessage = (event) => void events.push(event.data);
  Object.assign(globalThis, { caches });
  try {
    const create = evaluateGeneratedSourceV1(createPackedCoreLoaderV1.toString(), "createPackedCoreLoaderV1") as typeof createPackedCoreLoaderV1;
    const plain = create(quick);
    assert.equal(await plain.load(server.core, (response) => WebAssembly.compileStreaming(response)), null);
    plain.close();
    await packStaticSite(root, { partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    await caches.open(policy.cachePrefix + "old");
    const first = create(quick), compile = (response: Response) => WebAssembly.compileStreaming(response);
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
    const second = create(quick);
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
    const listener = new BroadcastChannel(policy.channel);
    listener.onmessage = (event) => { events.push(event.data); if (fault.code === "cancelled" && event.data.kind === "load") listener.postMessage({ kind: "cancel" }); };
    const loader = createPackedCoreLoaderV1(quick);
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

test("a connection broken inside a part continues at that byte and keeps the finished parts", async () => {
  const root = await site(), part = `${fixture.core}.gz.00${fixture.resume.brokenPart}`, server = await serve(root, part), caches = memoryCaches();
  Object.assign(globalThis, { caches });
  const loader = createPackedCoreLoaderV1({ ...quick, parallelParts: fixture.resume.parallelParts });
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
  const root = await site(), server = await serve(root), loader = createPackedCoreLoaderV1(quick);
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
    const commands: unknown[] = [], stop = watchPackedLoadsV1(dom.window.document, () => void (reloads += 1)), worker = new BroadcastChannel(policy.channel);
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
