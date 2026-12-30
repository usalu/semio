/** 🧪️ Exercises successful, cancelled, and incomplete core downloads against a shared fixture. */
import Ajv from "ajv";
import { afterEach, describe, expect, it, vi } from "vitest";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🧫️.json";
import { downloadNormsCores } from "./🟦️.ts";
import { createTransientCoreCacheV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/📥️transient/🟦️.ts";

afterEach(() => vi.unstubAllGlobals());

function memoryCache() {
  const entries = new Map<string, Response>();
  const cache = {
    keys: async () => [...entries.keys()].map(url => new Request(url)),
    match: async (key: string | Request) => entries.get(typeof key === "string" ? key : key.url)?.clone(),
    delete: async (key: string | Request) => entries.delete(typeof key === "string" ? key : key.url),
    put: async (key: string, value: Response) => { const bytes = await value.arrayBuffer(); entries.set(key, new Response(bytes, { headers: value.headers })); },
  };
  vi.stubGlobal("location", { origin: "https://example.test" });
  vi.stubGlobal("caches", { open: async () => cache });
  return entries;
}

const chunks = (lengths: number[]) => new ReadableStream<Uint8Array>({ start(controller) { for (const size of lengths) controller.enqueue(new Uint8Array(size)); controller.close(); } });

describe("core download recovery", () => {
  it("downloads a catalog accepted by Ajv and reports its bytes", async () => {
    expect(new Ajv().compile({ ...schema, $ref: "#/definitions/Catalog" })(fixture.catalog)).toBe(true);
    const request = (async (url: URL) => new Response(url.pathname.endsWith(".json") ? JSON.stringify(fixture.catalog) : new Uint8Array(3))) as typeof fetch;
    const progress: unknown[] = [];
    await downloadNormsCores("https://example.test/", ["example"], new AbortController().signal, (value) => progress.push(value), request);
    expect(progress).toEqual(fixture.progress);
  });

  it("downloads a group with aggregate progress and rejects missing guests before transfer", async () => {
    const { catalog, selection, progress: expected } = fixture.group;
    expect(new Ajv().compile({ ...schema, $ref: "#/definitions/Catalog" })(catalog)).toBe(true);
    expect(new Blob(catalog.modules.flatMap(module => module.files.map(file => new Uint8Array(file.bytes)))).size).toBe(expected[0]!.total);
    const requests: string[] = [], progress: unknown[] = [];
    const request = (async (url: URL) => { requests.push(url.pathname); return url.pathname.endsWith(".json") ? Response.json(catalog) : new Response(new Uint8Array(url.pathname.includes("/a/") ? 3 : 2)); }) as typeof fetch;
    await downloadNormsCores("https://example.test/", selection, new AbortController().signal, value => progress.push(value), request);
    expect(progress).toEqual(expected);
    expect(requests.length).toBe(3);
    requests.length = 0;
    await expect(downloadNormsCores("https://example.test/", ["a", "missing"], new AbortController().signal, () => {}, request)).rejects.toThrow("missing");
    expect(requests.length).toBe(1);
  });

  it("opens a cached norm during a connection interruption and refetches only for a new build version", async () => {
    memoryCache();
    let online = true, catalogRequests = 0, coreRequests = 0;
    const request = (async (url: URL) => {
      const catalog = url.pathname.endsWith(".json");
      if (catalog) catalogRequests++;
      else coreRequests++;
      if (!online) throw Error("offline");
      return catalog ? Response.json(fixture.catalog) : new Response(chunks([3]));
    }) as typeof fetch;
    const signals = () => new AbortController().signal;
    for (const step of fixture.manifestReuse) {
      online = step.online;
      const result = await downloadNormsCores("https://example.test/", ["example"], signals(), () => {}, request, step.version).then(() => "ready", (error: Error) => error.message);
      expect({ result, catalogRequests, coreRequests }).toEqual({ result: step.result, catalogRequests: step.catalogRequests, coreRequests: step.coreRequests });
    }
  });

  it("rejects an empty response body", async () => {
    const request = (async (url: URL) => url.pathname.endsWith(".json") ? Response.json(fixture.catalog) : new Response(null)) as typeof fetch;
    await expect(downloadNormsCores("https://example.test/", ["example"], new AbortController().signal, () => {}, request)).rejects.toThrow("Empty response body");
  });

  it("does not succeed or report bytes after cancellation even if a request ignores its signal", async () => {
    const controller = new AbortController();
    const request = (async (url: URL) => {
      if (url.pathname.endsWith(".json")) return Response.json(fixture.catalog);
      controller.abort();
      return new Response(new Uint8Array(3));
    }) as typeof fetch;
    const progress: unknown[] = [];
    await expect(downloadNormsCores("https://example.test/", ["example"], controller.signal, (value) => progress.push(value), request)).rejects.toThrow();
    expect(progress).toEqual(fixture.progress.slice(0, 1));
  });

  for (const row of fixture.transfers) for (const cached of [false, true]) it(`${row.name} raw bytes with cache ${cached}`, async () => {
    const entries = cached ? memoryCache() : undefined;
    expect(new Blob(row.chunks.map(size => new Uint8Array(size))).size === fixture.catalog.modules[0]!.files[0]!.bytes).toBe(row.valid);
    const request = (async (url: URL) => url.pathname.endsWith(".json") ? Response.json(fixture.catalog) : new Response(chunks(row.chunks))) as typeof fetch;
    const progress: number[] = [];
    const download = downloadNormsCores("https://example.test/", ["example"], new AbortController().signal, value => progress.push(value.loaded), request, 1);
    if (row.valid) await expect(download).resolves.toBeUndefined();
    else await expect(download).rejects.toThrow(/core byte count/i);
    expect(progress.every((value, index) => index === 0 || value >= progress[index - 1]!)).toBe(true);
    if (entries) expect(entries.size).toBe(row.valid ? 1 : 0);
  });

  it("removes cores staged before a later failed transfer", async () => {
    const entries = memoryCache();
    const catalog = { version: 1, modules: [{ pluginId: "example", files: [{ path: "example/first.wasm.gz.bin", bytes: 3 }, { path: "example/second.wasm.gz.bin", bytes: 3 }] }] };
    const request = (async (url: URL) => url.pathname.endsWith(".json") ? Response.json(catalog) : new Response(chunks(url.pathname.endsWith("first.wasm.gz.bin") ? [3] : [1]))) as typeof fetch;
    await expect(downloadNormsCores("https://example.test/", ["example"], new AbortController().signal, () => {}, request, 1)).rejects.toThrow(/core byte count/i);
    expect(entries.size).toBe(0);
  });

  it("reuses a verified cached entry and replaces a truncated one", async () => {
    const entries = memoryCache();
    let fetched = 0;
    const request = (async (url: URL) => { if (url.pathname.endsWith(".json")) return Response.json(fixture.catalog); fetched++; return new Response(chunks([3])); }) as typeof fetch;
    const download = () => downloadNormsCores("https://example.test/", ["example"], new AbortController().signal, () => {}, request, 1);
    await download();
    expect(fetched).toBe(1);
    const read = vi.spyOn(ReadableStream.prototype, "getReader");
    await download();
    expect(fetched).toBe(1);
    expect(read).not.toHaveBeenCalled();
    read.mockRestore();
    expect(entries.size).toBe(1);
    const actualKey = [...entries.keys()][0]!;
    entries.set(actualKey, new Response(new Uint8Array(1), { headers: { "x-semio-expires": String(Date.now() + 60000) } }));
    await download();
    expect(fetched).toBe(2);
    expect((await entries.get(actualKey)!.arrayBuffer()).byteLength).toBe(3);
  });

  it("does not trust an origin-supplied cache attestation", async () => {
    const entries = memoryCache(), url = "https://example.test/a.wasm.gz.bin?v=1";
    const response = new Response(chunks([3]), { headers: { "x-semio-verified-length": "3", "x-origin-private": "secret" } });
    const cache = createTransientCoreCacheV1("https://example.test");
    expect(await cache.write(url, response, new AbortController().signal, () => {})).toBe(true);
    expect(entries.get(url)!.headers.get("x-semio-verified-length")).toBeNull();
    expect(entries.get(url)!.headers.get("x-origin-private")).toBeNull();
  });

  it("removes staged entries after a subsequent network error", async () => {
    const entries = memoryCache();
    const catalog = { version: 1, modules: [{ pluginId: "example", files: [{ path: "example/first.wasm.gz.bin", bytes: 3 }, { path: "example/second.wasm.gz.bin", bytes: 3 }] }] };
    const request = (async (url: URL) => { if (url.pathname.endsWith(".json")) return Response.json(catalog); if (url.pathname.endsWith("second.wasm.gz.bin")) throw new Error("network failed"); return new Response(chunks([3])); }) as typeof fetch;
    await expect(downloadNormsCores("https://example.test/", ["example"], new AbortController().signal, () => {}, request, 1)).rejects.toThrow("network failed");
    expect(entries.size).toBe(0);
  });

  it("removes staged entries after cancellation between cores", async () => {
    const entries = memoryCache(), controller = new AbortController();
    const catalog = { version: 1, modules: [{ pluginId: "example", files: [{ path: "example/first.wasm.gz.bin", bytes: 3 }, { path: "example/second.wasm.gz.bin", bytes: 3 }] }] };
    const request = (async (url: URL) => { if (url.pathname.endsWith(".json")) return Response.json(catalog); if (url.pathname.endsWith("second.wasm.gz.bin")) controller.abort(); return new Response(chunks([3])); }) as typeof fetch;
    await expect(downloadNormsCores("https://example.test/", ["example"], controller.signal, () => {}, request, 1)).rejects.toThrow();
    expect(entries.size).toBe(0);
  });

  it("aborts a stalled body even when the transport ignores cancellation", async () => {
    const controller = new AbortController();
    let ready!: () => void, progressed!: () => void, pulls = 0;
    const stalled = new Promise<void>(resolve => { ready = resolve; });
    const first = new Promise<void>(resolve => { progressed = resolve; });
    const body = new ReadableStream<Uint8Array>({ pull(stream) { if (pulls++ === 0) stream.enqueue(new Uint8Array(1)); else ready(); } });
    const request = (async (url: URL) => url.pathname.endsWith(".json") ? Response.json(fixture.catalog) : new Response(body)) as typeof fetch;
    const download = downloadNormsCores("https://example.test/", ["example"], controller.signal, state => { if (state.loaded) progressed(); }, request);
    await Promise.all([stalled, first]);
    await Promise.resolve();
    controller.abort();
    await expect(Promise.race([download, new Promise((_, reject) => setTimeout(() => reject(new Error("abort timed out")), 1000))])).rejects.not.toThrow("abort timed out");
  });
});
