import { test, expect } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { once } from "node:events";
import { join, relative } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";
import { build } from "vite";
import Ajv from "ajv";
import packedSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json" with { type: "json" };
import { packStaticSite, PACKED_SITE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { createPackedCoreLoaderV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";
import { editorFiles } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🟦️.ts";
import { createFlowSession, registerWasmBindingsV1, type FlowWasmSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🪪️WasmSessionLoader/🟦️.tsx";
import { createPackedFlowBindingsV1 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🐢️deferred/packed-flow.ts";
import fixture from "./flow-packed-e2e.fixture.json" with { type: "json" };

test("Vite Flow URL, packed stage, exact inventory, loader and generated-style initializer agree", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "flow-e2e-"));
  const out = join(root, "out"), raw = Buffer.from(fixture.wasmHex, "hex");
  let server: ReturnType<typeof createServer> | undefined;
  let loader: ReturnType<typeof createPackedCoreLoaderV1> | undefined;
  const originalFetch = globalThis.fetch;
  try {
    await writeFile(join(root, "flow_core_bg.wasm"), raw);
    await writeFile(join(root, "binding.js"), `
export const logicalUrl = new URL("./flow_core_bg.wasm", import.meta.url).href;
export const bindingMarker = "flow-binding";
export default async function init(options = {}) {
  const source = options.module_or_path ?? fetch(logicalUrl);
  const input = await source;
  const result = input instanceof WebAssembly.Module ? await WebAssembly.instantiate(input, {}) : await WebAssembly.instantiateStreaming(input, {});
  return result.instance ? result.instance.exports : result.exports;
}
`);
    await build({ root, configFile: false, logLevel: "silent", base: "./", build: { outDir: out, assetsInlineLimit: 0, rollupOptions: { input: join(root, "binding.js"), preserveEntrySignatures: "strict", output: { entryFileNames: "binding.mjs", assetFileNames: "assets/[name]-[hash][extname]" } } } });
    const binding = await import(pathToFileURL(join(out, "binding.mjs")).href);
    const logical = relative(out, fileURLToPath(binding.logicalUrl)).replaceAll("\\", "/");
    expect(logical).toMatch(/^assets\/flow_core_bg-[\w-]+\.wasm$/u);
    globalThis.fetch = async (input, init) => {
      const url = new URL(String(input));
      if (url.protocol === "file:") return new Response(await readFile(url), { headers: { "content-type": "application/wasm" } });
      return originalFetch(input, init);
    };
    expect((await binding.default()).ans()).toBe(fixture.answer);
    expect(binding.bindingMarker).toBe("flow-binding");
    const selection = { version: 1, paths: [logical] };
    const validate = new Ajv({ strict: false }).compile({ ...packedSchema, $ref: "#/$defs/PackedSelectionV1" });
    expect(validate(selection)).toBe(true);
    expect(validate({ version: 1, paths: [logical, logical] })).toBe(false);
    expect(validate({ version: 1, paths: ["../escape.wasm"] })).toBe(false);
    await expect(packStaticSite(out, { selection: null as never })).rejects.toThrow();
    await expect(packStaticSite(out, { selection: { version: 1, paths: ["../escape.wasm"] } })).rejects.toThrow();
    await expect(packStaticSite(out, { selection: { version: 1, paths: ["assets/missing.wasm"] } })).rejects.toThrow();
    const stopped = new AbortController(); stopped.abort();
    await expect(packStaticSite(out, { selection, signal: stopped.signal })).rejects.toThrow();
    expect(await readFile(fileURLToPath(binding.logicalUrl))).toEqual(raw);
    const files = await packStaticSite(out, { selection, partBytes: fixture.partBytes, minimumPackedBytes: fixture.minimumPackedBytes });
    const manifest = JSON.parse(await readFile(join(out, PACKED_SITE_POLICY_V1.manifestFile), "utf8"));
    const entry = manifest.files.find((row: { path: string }) => row.path === logical);
    expect(entry).toBeDefined();
    expect(entry.bytes).toBe(raw.length);
    expect(entry.sha256).toBe(createHash("sha256").update(raw).digest("hex"));
    const parts = await Promise.all(entry.parts.map((part: { path: string }) => readFile(join(out, part.path))));
    expect(gunzipSync(Buffer.concat(parts))).toEqual(raw);
    expect(files.some(file => file.path === logical)).toBe(false);
    const required = [PACKED_SITE_POLICY_V1.manifestFile, ...entry.parts.map((part: { path: string }) => part.path)];
    const selected = editorFiles({ files, firstLoad: { generation2d: required } }, "generation2d");
    expect(required.every(path => selected.some(file => file.path === path))).toBe(true);
    const seen: string[] = [];
    let damage: "none" | "missing" | "corrupt" = "none";
    server = createServer(async (request, response) => {
      const incoming = decodeURIComponent(new URL(request.url!, "http://host").pathname).slice(1);
      const path = incoming.startsWith("poc/") ? incoming.slice("poc/".length) : incoming;
      seen.push(incoming);
      const bytes = await readFile(join(out, path)).catch(() => undefined);
      if (!bytes || damage === "missing" && path === entry.parts[0].path) { response.writeHead(404); response.end(); return; }
      if (damage === "corrupt" && path === entry.parts[0].path) bytes[0] = bytes[0]! ^ 1;
      response.writeHead(200, { "content-type": path.endsWith(".json") ? "application/json" : "application/octet-stream" }); response.end(bytes);
    });
    server.listen(0, "127.0.0.1"); await once(server, "listening");
    const address = server.address() as { port: number };
    const base = `http://127.0.0.1:${address.port}/`;
    for (const fault of ["missing", "corrupt"] as const) {
      damage = fault; seen.length = 0;
      const damaged = createPackedCoreLoaderV1({ ...PACKED_SITE_POLICY_V1, retryDelayMs: 1 }, undefined, "/poc/");
      try { await expect(damaged.load(new URL("poc/" + logical, base).href, WebAssembly.compileStreaming)).rejects.toMatchObject({ code: fault }); } finally { damaged.close(); }
      expect(seen).not.toContain("poc/" + logical);
    }
    damage = "none";
    for (const prefix of ["/", "/poc/"]) {
      seen.length = 0;
      loader = createPackedCoreLoaderV1({ ...PACKED_SITE_POLICY_V1, retryDelayMs: 1 }, undefined, prefix);
      const module = await loader.load(new URL(prefix.slice(1) + logical, base).href, WebAssembly.compileStreaming);
      expect(module).toBeInstanceOf(WebAssembly.Module);
      expect((await binding.default({ module_or_path: module })).ans()).toBe(fixture.answer);
      expect(binding.bindingMarker).toBe("flow-binding");
      expect(seen).not.toContain(prefix.slice(1) + logical);
      expect(seen).toContain(prefix.slice(1) + PACKED_SITE_POLICY_V1.manifestFile);
      expect(seen.filter(path => path.endsWith(".gz.000")).length).toBe(1);
      if (prefix === "/poc/") {
        const unused = async (): Promise<never> => { throw Error("unexpected engine"); };
        let source: unknown, namespace: unknown;
        const rawBindings = { surface: unused, editor: unused, nodeGraph: unused, async flow() { return { core: binding, initialize: () => binding.default(), browser: { async createFlowBrowserRuntime(options: {source: unknown; bindings?: unknown}) { source = options.source; namespace = options.bindings; return { openSession: () => ({ sessionId: 7 }) as unknown as FlowWasmSession }; } } }; } };
        const missing = createPackedFlowBindingsV1(rawBindings, new URL(prefix.slice(1) + "assets/flow_core_bg-OTHER123.wasm", base).href, new URL(prefix, base).href);
        try { const flow = await missing.bindings.flow(); await expect(flow.initialize()).rejects.toThrow("Packed Flow engine missing from manifest"); } finally { missing.close(); }
        expect(seen).not.toContain(prefix.slice(1) + "assets/flow_core_bg-OTHER123.wasm");
        const packed = createPackedFlowBindingsV1(rawBindings, new URL(prefix.slice(1) + logical, base).href, new URL(prefix, base).href);
        const retire = registerWasmBindingsV1(packed.bindings);
        const location = Object.getOwnPropertyDescriptor(globalThis, "location");
        if (!location) Object.defineProperty(globalThis, "location", { value: new URL(base), configurable: true });
        try { const session = await createFlowSession(); expect(session.sessionId).toBe(7); expect((source as { ans(): number }).ans()).toBe(fixture.answer); expect(namespace).toBe(binding); }
        finally { retire(); packed.close(); if (!location) Reflect.deleteProperty(globalThis, "location"); }
      }
      loader.close(); loader = undefined;
    }
  } finally {
    globalThis.fetch = originalFetch;
    loader?.close();
    if (server) { server.closeAllConnections(); const closed = once(server, "close"); server.close(); await closed; }
    await rm(root, { recursive: true, force: true });
  }
});

test("packed runtime is a browser-safe public plugin entry", async () => {
  const publicLoader = await import("@semio-tech/framework-plugin/browser-bundle/distribution/packed-loader");
  expect(publicLoader.createPackedCoreLoaderV1).toBe(createPackedCoreLoaderV1);
  expect(publicLoader.PACKED_LOADER_POLICY_V1.manifestFile).toBe(PACKED_SITE_POLICY_V1.manifestFile);
});
