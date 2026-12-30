import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, mkdtemp, readFile, rm, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";

const FCD = process.argv.includes("--fcd");
const ROOT = FCD ? resolve(process.cwd(), ".cache/b/p/m/c/fcd5b40dd5ba8ba8bd46c08aaef8dde87c05e398c85e227d89dc7d8579961edb/browser/prototype/flow") : resolve(process.cwd(), "..", "procedural.semio-tech.com");
const BUILD = FCD ? "fcd5b40dd5ba8ba8bd46c08aaef8dde87c05e398c85e227d89dc7d8579961edb" : "026c595a57b0cf6a";
const WASM = FCD ? "flow_core_bg.wasm" : "assets/flow_core_bg-BW06qc74.wasm";
const GLUE = FCD ? "flow_core.js" : "assets/flow_core-COfxIV-g.js";
const INPUT_BYTES = FCD ? 126094085 : 35873461;
const INPUT_SHA = FCD ? "553d4bcf5a87a39bbce3c9b416e71fd67c99284587e7949eb22699a01e1872a3" : "d428542436737802db6c8d5a96f0ea5c87667c7477ebc73a607ba46c5dc158ff";
const RAW_BYTES = FCD ? 35875837 : INPUT_BYTES;
const RAW_SHA = FCD ? "bb5dd779950b346c4bd53227883b684e1a0d6c83621de8d94a4b35cfa25b649a" : INPUT_SHA;
const GLUE_BYTES = FCD ? 78070 : 36337;
const GLUE_SHA = FCD ? "362fbe26bf71ef6ba704875c4deefd8d51f996a212fd932958613916e9453ff2" : "51dc1f12e7106e141990659e26dc50bff5d4f9eef890f5daf3b7c0431a1c22e7";
const GZIP_BYTES = FCD ? null : 7026095;
const loaderPath = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts");
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
if (FCD) {
  const marker = JSON.parse(await readFile(resolve(ROOT, ".semio-artifact.json"), "utf8"));
  const packageInfo = JSON.parse(await readFile(resolve(ROOT, "package.json"), "utf8"));
  assert.equal(marker.version, 1);
  assert.equal(marker.owner, "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/Cargo.toml:flow-browser");
  assert.deepEqual([...marker.files].sort(), ["flow_core.d.ts", "flow_core.js", "flow_core_bg.wasm", "flow_core_bg.wasm.d.ts", "package.json", "🌐️browser/🟦️.d.ts", "🌐️browser/🟨️.js", "🖥️host/🟨️.js"].sort());
  assert.equal(packageInfo.name, "@semio-tech/flow-core");
  assert.equal(packageInfo.semioWasmOwner?.mode, "prototype");
  assert.equal(packageInfo.semioWasmOwner?.sourceOwner, "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust");
} else {
  const listing = JSON.parse(await readFile(resolve(ROOT, "🔣️site.json"), "utf8"));
  assert.equal(listing.build, BUILD);
  for (const [path, bytes] of [[WASM, INPUT_BYTES], [GLUE, GLUE_BYTES]]) assert.equal(listing.files.find(file => file.path === path)?.bytes, bytes);
}
const glue = await readFile(resolve(ROOT, GLUE));
assert.equal(glue.length, GLUE_BYTES);
assert.equal(sha(glue), GLUE_SHA);
assert(glue.includes("module_or_path") && glue.includes("flowAttachSurfaceCanvas"));
const originalSource = resolve(ROOT, WASM), before = await stat(originalSource, { bigint: true });
let source = originalSource;
assert.equal(before.size, BigInt(INPUT_BYTES));
const originalHash = createHash("sha256");
for await (const chunk of createReadStream(source, { highWaterMark: 65536 })) originalHash.update(chunk);
assert.equal(originalHash.digest("hex"), INPUT_SHA);
const loaderSource = await readFile(loaderPath, "utf8");
assert(loaderSource.includes("export async function compilePublishedCoreModuleV1"));
const loader = new Bun.Transpiler({ loader: "ts" }).transformSync(loaderSource);
assert(loader.includes("compilePublishedCoreModuleV1"));
const after = await stat(source, { bigint: true });
assert(before.dev === after.dev && before.ino === after.ino && before.size === after.size && before.mtimeNs === after.mtimeNs);
console.log(JSON.stringify({ stage: "static", build: BUILD, wasm: WASM, rawBytes: INPUT_BYTES, rawSha256: INPUT_SHA, glue: GLUE, glueSha256: GLUE_SHA, commonLoader: loaderPath }));
if (process.argv.includes("--check")) process.exit(0);

let scratch, browser;
const stop = new AbortController();
const cancel = () => { stop.abort(new Error("Probe cancelled")); void browser?.close(); };
if (FCD) { process.once("SIGINT", cancel); process.once("SIGTERM", cancel); }
try {
  if (FCD) {
    const generated = resolve(import.meta.dirname, "🗑️generated");
    await mkdir(generated, { recursive: true });
    scratch = await mkdtemp(resolve(generated, "fg-"));
    source = resolve(scratch, "f.wasm");
    await copyFile(originalSource, source);
    stop.signal.throwIfAborted();
    const stripPath = resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/✂️strip/🟦️.ts");
    const { stripWasm } = await import(pathToFileURL(stripPath).href);
    assert.equal(await stripWasm(scratch, ["f.wasm"], { signal: stop.signal }), INPUT_BYTES - RAW_BYTES);
    const stripped = createHash("sha256");
    for await (const chunk of createReadStream(source, { highWaterMark: 65536 })) stripped.update(chunk);
    assert.equal((await stat(source)).size, RAW_BYTES);
    assert.equal(stripped.digest("hex"), RAW_SHA);
    console.log(JSON.stringify({ stage: "stripped", bytes: RAW_BYTES, sha256: RAW_SHA }));
  }

if (!process.argv.includes("--prepare-check")) {
const { chromium } = await import("@playwright/test");
let transfer, calls = 0;
const failures = [], requests = [];
const server = createServer((request, response) => {
  const path = new URL(request.url, "http://127.0.0.1").pathname;
  requests.push(path);
  if (path === "/") { response.writeHead(200, { "content-type": "text/html" }); response.end("<!doctype html><title>Flow gzip probe</title>"); return; }
  if (path === "/flow-glue.js") { response.writeHead(200, { "content-type": "text/javascript" }); response.end(glue); return; }
  if (path === "/loader.js") { response.writeHead(200, { "content-type": "text/javascript" }); response.end(loader); return; }
  if (path !== "/engine.gz.bin" || ++calls !== 1) { response.writeHead(404); response.end(); return; }
  response.writeHead(200, { "content-type": "application/octet-stream", "cache-control": "no-store" });
  let rawBytes = 0, gzipBytes = 0;
  const rawHash = createHash("sha256"), gzipHash = createHash("sha256");
  const rawCounter = new Transform({ transform(chunk, _encoding, done) { rawBytes += chunk.length; rawHash.update(chunk); done(null, chunk); } });
  const gzipCounter = new Transform({ transform(chunk, _encoding, done) { gzipBytes += chunk.length; gzipHash.update(chunk); done(null, chunk); } });
  transfer = pipeline(createReadStream(source, { highWaterMark: 65536 }), rawCounter, createGzip({ level: 6 }), gzipCounter, response).then(() => ({ rawBytes, rawSha256: rawHash.digest("hex"), gzipBytes, gzipSha256: gzipHash.digest("hex") }));
  void transfer.catch(error => failures.push(String(error)));
});
await new Promise(ready => server.listen(0, "127.0.0.1", ready));
try {
  stop.signal.throwIfAborted();
  browser = await chromium.launch({ args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
  stop.signal.throwIfAborted();
  const page = await browser.newPage();
  page.on("pageerror", error => failures.push(error.message));
  await page.goto("http://127.0.0.1:" + server.address().port + "/");
  const result = await page.evaluate(async ({ rawBytes }) => {
    const [{ compilePublishedCoreModuleV1 }, core] = await Promise.all([import("/loader.js"), import("/flow-glue.js")]);
    const response = await fetch("/engine.gz.bin", { cache: "no-store" });
    const encoding = response.headers.get("content-encoding");
    let decoded = 0;
    const grant = (stream, maximum) => stream.pipeThrough(new TransformStream({
      transform(chunk, controller) { decoded += chunk.byteLength; if (decoded > maximum) throw Error("Flow decompressed extent exceeded"); controller.enqueue(chunk); },
      flush() { if (decoded !== maximum) throw Error("Flow decompressed extent incomplete"); },
    }));
    const module = await compilePublishedCoreModuleV1(response, "/engine.gz.bin", rawBytes, grant);
    const exports = await core.default({ module_or_path: module });
    return { encoding, decoded, module: module instanceof WebAssembly.Module, memory: exports.memory instanceof WebAssembly.Memory, allocate: typeof exports.flow_bridge_allocate, surfaceBinding: typeof core.flowAttachSurfaceCanvas };
  }, { rawBytes: RAW_BYTES });
  assert(transfer, "Browser did not request the gzip payload");
  const receipt = await transfer;
  assert.deepEqual(result, { encoding: null, decoded: RAW_BYTES, module: true, memory: true, allocate: "function", surfaceBinding: "function" });
  assert.equal(receipt.rawBytes, RAW_BYTES);
  assert.equal(receipt.rawSha256, RAW_SHA);
  assert(receipt.gzipBytes > 0 && receipt.gzipBytes < RAW_BYTES);
  assert.equal(calls, 1);
  assert(!requests.some(path => path.endsWith(".wasm")), "Raw Wasm was requested");
  assert.deepEqual(failures, []);
  const final = await stat(originalSource, { bigint: true });
  assert(before.dev === final.dev && before.ino === final.ino && before.size === final.size && before.mtimeNs === final.mtimeNs);
  stop.signal.throwIfAborted();
  console.log(JSON.stringify({ stage: "browser", build: BUILD, browser: browser.version(), result, receipt, priorNodeGzipBytes: GZIP_BYTES, requests }));
} finally { await browser?.close(); await new Promise(done => server.close(done)); }

}
} finally {
  if (FCD) { process.removeListener("SIGINT", cancel); process.removeListener("SIGTERM", cancel); }
  if (scratch) await rm(scratch, { recursive: true, force: true });
}
