import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, mkdtemp, readFile, rm, stat } from "node:fs/promises";
import { createServer } from "node:http";
import { once } from "node:events";
import { join, relative, resolve, sep } from "node:path";
import { gunzipSync } from "node:zlib";
import { chromium, webkit } from "@playwright/test";
const browserKind = process.argv.includes("--webkit") ? "webkit" : "chromium";
import { stripWasm } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/✂️strip/🟦️.ts";
import { packStaticSite, PACKED_SITE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";

const product = resolve(".cache/b/p/m/c/fcd5b40dd5ba8ba8bd46c08aaef8dde87c05e398c85e227d89dc7d8579961edb/browser/prototype/flow");
const original = join(product, "flow_core_bg.wasm"), gluePath = join(product, "flow_core.js");
const originalBytes = 126094085, strippedBytes = 35875837;
const originalSha = "553d4bcf5a87a39bbce3c9b416e71fd67c99284587e7949eb22699a01e1872a3";
const strippedSha = "bb5dd779950b346c4bd53227883b684e1a0d6c83621de8d94a4b35cfa25b649a";
const glueSha = "362fbe26bf71ef6ba704875c4deefd8d51f996a212fd932958613916e9453ff2";
const hash = async path => { const sha = createHash("sha256"); for await (const chunk of createReadStream(path)) sha.update(chunk); return sha.digest("hex"); };
const before = await stat(original, { bigint: true }), marker = JSON.parse(await readFile(join(product, ".semio-artifact.json"), "utf8"));
assert.equal(before.size, BigInt(originalBytes)); assert.equal(await hash(original), originalSha);
assert.equal(marker.owner, "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📦️packages/🦀️rust/Cargo.toml:flow-browser");
const glue = await readFile(gluePath); assert.equal(createHash("sha256").update(glue).digest("hex"), glueSha);
const adapterBuild = await Bun.build({ entrypoints: [resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🐢️deferred/packed-flow.ts")], target: "browser", write: false });
assert(adapterBuild.success); const adapter = await adapterBuild.outputs[0].text();
const generated = join(import.meta.dirname, "🗑️generated"); await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "fgp-")), logical = "assets/flow_core_bg-ABCD1234.wasm";
let browser, server;
const stop = new AbortController();
const cancel = () => { stop.abort(); void browser?.close(); };
process.once("SIGINT", cancel); process.once("SIGTERM", cancel);
try {
  await mkdir(join(scratch, "assets")); await copyFile(original, join(scratch, logical));
  assert.equal(await stripWasm(scratch, [logical], { signal: stop.signal }), originalBytes - strippedBytes);
  assert.equal((await stat(join(scratch, logical))).size, strippedBytes); assert.equal(await hash(join(scratch, logical)), strippedSha);
  const files = await packStaticSite(scratch, { selection: { version: 1, paths: [logical] }, signal: stop.signal });
  const manifest = JSON.parse(await readFile(join(scratch, PACKED_SITE_POLICY_V1.manifestFile), "utf8")), entry = manifest.files[0];
  assert.equal(manifest.files.length, 1); assert.equal(entry.path, logical); assert.equal(entry.bytes, strippedBytes); assert.equal(entry.sha256, strippedSha);
  const parts = await Promise.all(entry.parts.map(part => readFile(join(scratch, part.path))));
  for (let i = 0; i < parts.length; i++) { assert.equal(parts[i].length, entry.parts[i].bytes); assert.equal(createHash("sha256").update(parts[i]).digest("hex"), entry.parts[i].sha256); }
  const inflated = gunzipSync(Buffer.concat(parts)); assert.equal(inflated.length, strippedBytes); assert.equal(createHash("sha256").update(inflated).digest("hex"), strippedSha);
  assert(!files.some(file => file.path === logical));
  const seen = [], errors = [];
  server = createServer(async (request, response) => {
    const pathname = decodeURIComponent(new URL(request.url, "http://host").pathname);
    seen.push(pathname);
    if (pathname === "/") { response.writeHead(200, { "content-type": "text/html" }); response.end("<!doctype html><title>Flow packed</title>"); return; }
    if (pathname === "/adapter.js") { response.writeHead(200, { "content-type": "text/javascript" }); response.end(adapter); return; }
    if (pathname === "/glue.js") { response.writeHead(200, { "content-type": "text/javascript" }); response.end(glue); return; }
    if (!pathname.startsWith("/poc/")) { response.writeHead(404); response.end(); return; }
    const file = resolve(scratch, "." + pathname.slice(4)), local = relative(scratch, file);
    if (local === ".." || local.startsWith(".." + sep)) { response.writeHead(403); response.end(); return; }
    const bytes = await readFile(file).catch(() => undefined);
    if (!bytes) { response.writeHead(404); response.end(); return; }
    response.writeHead(200, { "content-type": pathname.endsWith(".json") ? "application/json" : "application/octet-stream", "cache-control": "no-store" }); response.end(bytes);
  });
  server.listen(0, "127.0.0.1"); await once(server, "listening");
  const base = `http://127.0.0.1:${server.address().port}/`;
  browser = browserKind === "webkit" ? await webkit.launch() : await chromium.launch({ args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
  const page = await browser.newPage(); page.on("pageerror", error => errors.push(error.message)); await page.goto(base);
  const observed = await page.evaluate(async ({ base, logical }) => {
    const [{ createPackedFlowBindingsV1 }, core] = await Promise.all([import("/adapter.js"), import("/glue.js")]);
    const unused = async () => { throw Error("unused"); };
    const source = { surface: unused, editor: unused, nodeGraph: unused, async flow() { return { core, browser: {}, initialize: () => core.default() }; } };
    const packed = createPackedFlowBindingsV1(source, new URL("poc/" + logical, base).href, new URL("poc/", base).href);
    try { const flow = await packed.bindings.flow(); const exports = await flow.initialize(); return { sameNamespace: flow.core === core, memory: exports.memory instanceof WebAssembly.Memory, allocate: typeof exports.flow_bridge_allocate, surfaceBinding: typeof core.flowAttachSurfaceCanvas }; }
    finally { packed.close(); }
  }, { base, logical });
  assert.deepEqual(observed, { sameNamespace: true, memory: true, allocate: "function", surfaceBinding: "function" });
  assert(seen.includes("/poc/" + PACKED_SITE_POLICY_V1.manifestFile)); assert(!seen.includes("/poc/" + logical));
  for (const part of entry.parts) assert(seen.includes("/poc/" + part.path));
  assert.deepEqual(errors, []);
  const after = await stat(original, { bigint: true });
  assert(before.dev === after.dev && before.ino === after.ino && before.size === after.size && before.mtimeNs === after.mtimeNs);
  console.log(JSON.stringify({ stage: "packed-fcd-browser", browserEngine: browserKind, browser: browser.version(), logical, rawBytes: strippedBytes, rawSha256: strippedSha, encodedBytes: entry.encodedBytes, parts: entry.parts, observed, requests: seen }));
} finally {
  process.removeListener("SIGINT", cancel); process.removeListener("SIGTERM", cancel);
  await browser?.close();
  if (server) { server.closeAllConnections(); const closed = once(server, "close"); server.close(); await closed; }
  await rm(scratch, { recursive: true, force: true });
}
