import assert from "node:assert/strict";
import { readFile, writeFile, mkdtemp, mkdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { createServer } from "node:http";
import { once } from "node:events";
import { pathToFileURL } from "node:url";
import { gunzipSync, gzipSync } from "node:zlib";
import { tmpdir } from "node:os";
import { test } from "bun:test";
import { copyBrowserArtifacts } from "../../🟦️.ts";
import { compressBrowserCore, gzipCoreLoader } from "../🟦️.ts";
import { boundedCoreInputV1 } from "../🚿️bounded-input/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import { compilePublishedCoreModuleV1 } from "../../../../../🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts";
import { grantWasmMemoryStreamV1 } from "../../../../../../../../🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts";
import { trackBootDownload } from "../../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import { evaluateGeneratedSourceV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

test("the browser core input preserves bytes in bounded chunks", async () => {
  const data = Uint8Array.from({ length: fixture.boundedInput.sourceBytes }, (_, index) => index % 251);
  const input = new ReadableStream<Uint8Array>({ start(controller) { controller.enqueue(data); controller.close(); } });
  const reader = boundedCoreInputV1(input).getReader();
  const chunks: Uint8Array[] = [];
  for (;;) {
    const result = await reader.read();
    if (result.done) break;
    chunks.push(result.value);
  }
  assert.deepEqual(chunks.map(chunk => chunk.byteLength), fixture.boundedInput.chunkSizes);
  assert.deepEqual(Buffer.concat(chunks), Buffer.from(data));
  assert.equal(input.locked, false);
});

test("cancelling a compressed core discards the buffered remainder and releases its source", async () => {
  let pulls = 0;
  let cancelled: unknown;
  const input = new ReadableStream<Uint8Array>({
    pull(controller) {
      pulls++;
      controller.enqueue(new Uint8Array(fixture.boundedInput.sourceBytes));
    },
    cancel(reason) {
      cancelled = reason;
    },
  }, { highWaterMark: 0 });
  const reader = boundedCoreInputV1(input).getReader();
  assert.equal(pulls, 0);
  assert.equal((await reader.read()).value?.byteLength, fixture.boundedInput.chunkSizes[0]);
  assert.equal(pulls, 1);
  await reader.cancel("release cancelled");
  assert.equal(cancelled, "release cancelled");
  assert.equal(input.locked, false);
});

test("cancelling while a compressed core read is pending releases its source", async () => {
  const started = Promise.withResolvers<void>();
  const input = new ReadableStream<Uint8Array>({
    pull() {
      started.resolve();
    },
  }, { highWaterMark: 0 });
  const reader = boundedCoreInputV1(input).getReader();
  const pending = reader.read();
  await started.promise;
  await reader.cancel();
  assert.deepEqual(await pending, { done: true, value: undefined });
  assert.equal(input.locked, false);
});

test("the encoded delivery compiles to the same WebAssembly function", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "core-"));
  try {
    const core = Buffer.from(fixture.moduleHex, "hex");
    const binding = `async function fetchCompile (url) {
      if (url.protocol === "file:") {
        const _fs = await import('node:fs/promises');
        return WebAssembly.compile(await _fs.readFile(url));
      }
      return fetch(url).then(WebAssembly.compileStreaming);
    }
    export function load(base) { return fetchCompile(new URL('./${fixture.source}', base)); }`;
    const input = join(root, "staged"), outputRoot = join(root, "site");
    await mkdir(input);
    await writeFile(join(input, fixture.source), core);
    await writeFile(join(input, "answer.js"), binding);
    await writeFile(join(input, ".semio-artifact.json"), JSON.stringify({version: 1, owner: "fixture", files: ["answer.js", fixture.source]}));
    await copyBrowserArtifacts(outputRoot, [{root: input, owner: "fixture", destination: "modules"}], {gzipComponentCores: true, gzipLevel: fixture.gzipLevel});
    const output = join(outputRoot, "modules", "answer.js");
    const encoded = await readFile(join(outputRoot, "modules", fixture.encoded));
    assert.equal(encoded[8], fixture.gzipExtraFlags);
    assert.deepEqual(gunzipSync(encoded), core);
    const failed = join(root, "failed.bin");
    await assert.rejects(compressBrowserCore(join(root, "absent"), failed), {code: "ENOENT"});
    await assert.rejects(readFile(failed), {code: "ENOENT"});
    await assert.rejects(compressBrowserCore(join(input, fixture.source), failed, AbortSignal.abort()));
    await assert.rejects(readFile(failed), {code: "ENOENT"});
    await assert.rejects(compressBrowserCore(join(input, fixture.source), output), {code: "EEXIST"});
    await assert.rejects(readFile(join(outputRoot, "modules", fixture.source)), {code: "ENOENT"});
    const { load } = await import(pathToFileURL(output).href);
    const server = createServer((request, response) => {
      if (request.url === "/" + fixture.encoded) response.end(encoded);
      else response.writeHead(404).end();
    });
    server.listen(0, "127.0.0.1");
    try {
      await once(server, "listening");
      const address = server.address();
      assert.ok(address && typeof address === "object");
      const origin = new URL("http://127.0.0.1:" + address.port);
      for (const base of [origin, pathToFileURL(output)]) {
        const instance = await WebAssembly.instantiate(await load(base));
        assert.equal((instance.exports.ans as () => number)(), fixture.result);
      }
      await assert.rejects(load(new URL("/missing/", origin)), /404/);
    } finally {
      server.close();
      server.closeAllConnections();
      await once(server, "close");
    }
    assert.throws(() => gzipCoreLoader("export default 1", [fixture.source]));
  } finally { await rm(root, { recursive: true, force: true }); }
});

function shardCompiler(source: string, packedCores: object, globals: object = {}, memoryBytes?: number) {
  const grant = source.indexOf("const grantWasmMemoryStream =");
  const compilerEnd = source.indexOf("function createPackedCoreLoaderV1", grant);
  const loader = source.indexOf("const coreModules = new ShardCoreModules(", compilerEnd);
  const end = source.indexOf("const coreModuleHolder", loader);
  assert.ok(grant >= 0 && compilerEnd > grant && loader > compilerEnd && end > loader);
  return evaluateGeneratedSourceV1(source.slice(grant, compilerEnd) + source.slice(loader, end), `((url) => coreModules.compile(url, ${memoryBytes ?? null}))`, {
    self: {},
    packedCores,
    trackBootDownload,
    ShardCoreModules: class {
      readonly compile: (url: string) => Promise<WebAssembly.Module>;
      constructor(compile: (url: string) => Promise<WebAssembly.Module>) { this.compile = compile; }
    },
    ...globals,
  });
}

test("an activation factory requests encoded cores through the generated shard loader", async () => {
  const source = `export function instantiate(getCoreModule, imports, instantiateCore, options) {
    return getCoreModule('${fixture.source}');
  }`;
  assert.throws(() => gzipCoreLoader(source, [fixture.source, "answer.core2.wasm"]), /Missing factory request/);
  assert.throws(() => gzipCoreLoader(source, ["answer.core2.wasm"]), /Missing staged core/);
  const factory = gzipCoreLoader(source, [fixture.source]);
  const { instantiate } = await import("data:text/javascript;base64," + Buffer.from(factory).toString("base64"));
  const { shardWorkerActorLoadingSource } = await import("../../../🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts");
  const worker = shardWorkerActorLoadingSource();
  const compile = shardCompiler(worker, { load: async () => null });
  const core = Buffer.from(fixture.moduleHex, "hex");
  const requests: string[] = [];
  const server = createServer((request, response) => {
    requests.push(request.url!);
    if (request.url === "/" + fixture.encoded + "?v=test") response.end(gzipSync(core));
    else if (request.url === "/" + fixture.source) response.writeHead(200, {"Content-Type": "application/wasm"}).end(core);
    else response.writeHead(404).end();
  });
  server.listen(0, "127.0.0.1");
  try {
    await once(server, "listening");
    const address = server.address();
    assert.ok(address && typeof address === "object");
    const origin = "http://127.0.0.1:" + address.port + "/";
    const module = await instantiate((name: string) => compile(origin + name + "?v=test"));
    for (const compiled of [module, await compile(origin + fixture.source)]) {
      const instance = await WebAssembly.instantiate(compiled as WebAssembly.Module);
      assert.equal((instance.exports.ans as () => number)(), fixture.result);
    }
    assert.deepEqual(requests, ["/" + fixture.encoded + "?v=test", "/" + fixture.source]);
    await assert.rejects(compile(origin + "missing.core.wasm.gz.bin"), /404/);
  } finally {
    server.close();
    server.closeAllConnections();
    await once(server, "close");
  }
});

test("the shard loads a small raw core through its static site without probing a packed manifest", async () => {
  const { shardWorkerActorLoadingSource } = await import("../../../🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts");
  const source = shardWorkerActorLoadingSource();
  const url = "https://components-test.invalid/" + fixture.source;
  for (const row of fixture.coreRouteCases) {
    let packedProbes = 0;
    const compile = shardCompiler(source, { load: async () => { packedProbes++; return null; } }, {
      self: row.staticSite ? { __semioRoutes: () => false } : {},
      fetch: async (target: string) => {
        assert.equal(target, url);
        return new Response(Buffer.from(fixture.moduleHex, "hex"), {headers: {"content-type": "application/wasm"}});
      },
    });
    const instance = await WebAssembly.instantiate(await compile(url) as WebAssembly.Module);
    assert.equal((instance.exports.ans as () => number)(), fixture.result);
    assert.equal(packedProbes, row.packedProbes, `Packed probes for static site ${row.staticSite}`);
  }
});

test("the shard compiles a memory-granted core through the streaming engine", async () => {
  const { shardWorkerActorLoadingSource } = await import("../../../🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts");
  const source = shardWorkerActorLoadingSource();
  const memory = fixture.grantedMemory;
  const raw = Buffer.from(memory.moduleHex, "hex");
  const url = "https://components-test.invalid/answer.core.wasm.gz.bin";
  const packedUrl = "https://components-test.invalid/packed.core.wasm";
  let streaming = 0;
  const response = (bytes: Uint8Array) => new Response(new ReadableStream<Uint8Array>({
    start(controller) {
      for (const byte of bytes) controller.enqueue(Uint8Array.of(byte));
      controller.close();
    },
  }), { headers: { "content-type": "application/wasm" } });
  const wasm = {
    compileStreaming: async (bytes: Response) => {
      streaming++;
      return WebAssembly.compileStreaming(bytes);
    },
    compile: async () => assert.fail("A memory grant must not buffer the complete Wasm core."),
  };
  const compile = shardCompiler(source, { load: async (name: string, load: (bytes: Response) => Promise<WebAssembly.Module>) => name === packedUrl ? load(response(raw)) : null }, {
    fetch: async () => response(gzipSync(raw)),
    WebAssembly: wasm,
  }, memory.pageBytes * memory.pages);
  for (const name of [url, packedUrl]) {
    const module = await compile(name) as WebAssembly.Module;
    const instance = await WebAssembly.instantiate(module);
    const exported = instance.exports.memory as WebAssembly.Memory;
    assert.equal(exported.grow(1), memory.initialPages);
    assert.throws(() => exported.grow(1), RangeError);
    assert.deepEqual(WebAssembly.Module.customSections(module, "end").map(bytes => Buffer.from(bytes).toString("hex")), [memory.customHex]);
  }
  assert.equal(streaming, 2);
});

test("memory grants forward the module preamble before the core finishes and release on cancellation", async () => {
  const preamble = Buffer.from(fixture.grantedMemory.moduleHex, "hex").subarray(0, 8);
  let cancelled: unknown;
  const source = new ReadableStream<Uint8Array>({
    start(controller) { controller.enqueue(preamble); },
    cancel(reason) { cancelled = reason; },
  }, { highWaterMark: 0 });
  const reader = grantWasmMemoryStreamV1(source, fixture.grantedMemory.pageBytes).getReader();
  assert.deepEqual((await reader.read()).value, preamble);
  await reader.cancel("release cancelled");
  assert.equal(cancelled, "release cancelled");
  assert.equal(source.locked, false);
});

test("memory grants refuse oversize minima and invalid memory section lengths", async () => {
  const memory = fixture.grantedMemory;
  for (const [hex, failure] of [
    [memory.tooLargeHex, /guest-memory.minimum-exceeds-grant/],
    [memory.invalidLengthHex, /guest-memory.module-invalid/],
  ] as const) {
    const input = new Response(Buffer.from(hex, "hex")).body!;
    const granted = grantWasmMemoryStreamV1(input, memory.pageBytes * memory.pages);
    await assert.rejects(new Response(granted).arrayBuffer(), failure);
    assert.equal(input.locked, false);
  }
});

test("a rejected browser memory grant cancels and releases the fetched source", async () => {
  const memory = fixture.grantedMemory;
  const bytes = Buffer.from(memory.moduleHex, "hex");
  for (const payload of [bytes, gzipSync(bytes)]) {
    let cancelled: unknown;
    const body = new ReadableStream<Uint8Array>({
      start(controller) { controller.enqueue(payload); },
      cancel(reason) { cancelled = reason; },
    }, { highWaterMark: 0 });
    await assert.rejects(compilePublishedCoreModuleV1(new Response(body), fixture.encoded, memory.pageBytes - 1, grantWasmMemoryStreamV1), /guest-memory.maximum-invalid/);
    assert.match(String(cancelled), /guest-memory.maximum-invalid/);
    assert.equal(body.locked, false);
  }
});

test("streamed gzip compilation releases the fetched source on completion", async () => {
  const memory = fixture.grantedMemory;
  const compressed = gzipSync(Buffer.from(memory.moduleHex, "hex"));
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      controller.enqueue(compressed.subarray(0, 1));
      controller.enqueue(new Uint8Array(0));
      controller.enqueue(compressed.subarray(1));
      controller.close();
    },
  });
  const result = await compilePublishedCoreModuleV1(new Response(body), fixture.encoded, memory.pageBytes * memory.pages, grantWasmMemoryStreamV1);
  assert.ok(result instanceof WebAssembly.Module);
  assert.equal(body.locked, false);
});

test("the memory metadata rewrite preserves all other core bytes", async () => {
  const { moduleHex, pageBytes, pages, patchedHex } = fixture.grantedMemory;
  const input = new Response(Buffer.from(moduleHex, "hex")).body!;
  const granted = grantWasmMemoryStreamV1(input, pageBytes * pages);
  assert.equal(Buffer.from(await new Response(granted).arrayBuffer()).toString("hex"), patchedHex);
});
