import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdtemp, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { chromium, firefox, webkit } from "playwright";
import { cleanFirefoxHome } from "./clean-firefox-home.ts";

const [mode, ...engines] = process.argv.slice(2);
assert(mode === "base" || mode === "stage" || mode === "worker");
const browsers = { chromium, firefox, webkit };
assert(engines.length && engines.every(name => Object.hasOwn(browsers, name)));
const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "mp");
const sourceFile = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts";
const manifest = await Bun.file(join(stage, "stage.json")).json();
const source = await readFile(mode === "base" ? join(stage, "base", manifest.bases[sourceFile]) : join(stage, "tree", sourceFile), "utf8");
const { coreHex } = await Bun.file(join(stage, "tree", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🧪️tests/🧫️fixtures/🔣️.json")).json();
const wasm = Buffer.from(coreHex, "hex");
const expected = WebAssembly.Module.exports(await WebAssembly.compile(wasm));
const transpile = new Bun.Transpiler({ loader: "ts" });
const code = transpile.transformSync(source);
const worker = join(generated, "r", "tree");
const workerFetch = mode === "worker" ? transpile.transformSync(await readFile(join(worker, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🚚️fetch/🟦️.ts"), "utf8")) : undefined;
if (workerFetch) assert.match(await readFile(join(worker, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts"), "utf8"), /trackBootDownload\(url, fetchPublishedCoreResponse\(url\),/u);

for (const name of engines as Array<keyof typeof browsers>) {
  const close = Promise.withResolvers<boolean>();
  const server = createServer((request, response) => {
    switch (request.url) {
      case "/":
        response.setHeader("Content-Type", "text/html; charset=utf-8");
        response.end("<!doctype html><title>Core transport test</title>");
        break;
      case "/payload.js":
        response.setHeader("Content-Type", "text/javascript; charset=utf-8");
        response.end(code);
        break;
      case "/fetch.js":
        assert(workerFetch);
        response.setHeader("Content-Type", "text/javascript; charset=utf-8");
        response.end(workerFetch);
        break;
      case "/unavailable":
        response.writeHead(503, { "Content-Type": "application/wasm", "Cache-Control": "no-store" });
        response.write(Buffer.alloc(4096));
        response.once("close", () => close.resolve(!response.writableEnded));
        break;
      case "/raw":
      case "/gzip":
        response.setHeader("Content-Type", "application/wasm");
        response.end(request.url === "/gzip" ? gzipSync(wasm) : wasm);
        break;
      default:
        response.writeHead(404).end();
    }
  });
  const firefoxHome = name === "firefox" ? await mkdtemp(join(generated, "firefox-home-")) : undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  const listening = once(server, "listening");
  server.listen(0, "127.0.0.1");
  try {
    await listening;
    browser = await browsers[name].launch({ headless:true, ...(firefoxHome ? { env:{...process.env,CFFIXED_USER_HOME:firefoxHome} } : {}) });
    const address = server.address();
    assert(address && typeof address !== "string");
    const page = await browser.newPage();
    await page.goto("http://127.0.0.1:" + address.port);
    const result = await page.evaluate(async (useWorkerFetch) => {
      const moduleUrl = new URL("/payload.js", location.href).href;
      const { compilePublishedCoreModuleV1: compile } = await import(moduleUrl);
      const withoutGrant = () => { throw Error("Unexpected core memory grant"); };
      const fetchUrl = new URL("/fetch.js", location.href).href;
      const fetchCore = useWorkerFetch ? (await import(fetchUrl)).fetchPublishedCoreResponseV1 : fetch;
      let error = "";
      try { await compile(await fetchCore("/unavailable"), "/unavailable", 1024, withoutGrant); }
      catch (reason) { error = String(reason); }
      const exports = [];
      for (const path of ["/raw", "/gzip"]) {
        const response = await fetchCore(path);
        exports.push(WebAssembly.Module.exports(await compile(response, path, undefined, withoutGrant)));
      }
      return { error, exports };
    }, mode === "worker");
    assert.match(result.error, /Component core fetch failed \(503\)/u);
    assert.deepEqual(result.exports, [expected, expected]);
    const timeout = setTimeout(() => close.resolve(false), 1900);
    try { assert.equal(await close.promise, true, name + " kept its HTTP error body open"); }
    finally { clearTimeout(timeout); }
    console.log(name + " passed HTTP 503 cancellation and raw and gzip core compilation");
  } finally {
    server.closeAllConnections();
    server.close();
    await browser?.close();
    if (firefoxHome) await cleanFirefoxHome(firefoxHome);
  }
}
