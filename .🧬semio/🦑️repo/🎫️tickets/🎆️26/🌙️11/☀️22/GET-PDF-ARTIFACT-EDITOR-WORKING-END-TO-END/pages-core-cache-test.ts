import assert from "node:assert/strict";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { shardWorkerActorLoadingSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts";

/** 🧊️ Verify the generated worker's HTTP cache behaviour in Chromium across page reloads. */
const fixture = JSON.parse(readFileSync(new URL("./pages-core-cache-cases.json", import.meta.url), "utf8"));
const { chromium } = createRequire(join(process.cwd(), "package.json"))("playwright") as typeof import("playwright");
const scenarios = [fixture.sameRevision, fixture.newRevision, fixture.unstamped, fixture.invalidStamp, fixture.nonCacheable];
const counts = new Map<string, number>();
const bindings = shardWorkerActorLoadingSource() + `
self.onmessage = async ({ data }) => {
  try {
    await coreModules.acquire("editor", data);
    self.postMessage("ready");
  } catch (error) {
    self.postMessage(String(error));
  }
};`;
const server = createServer((request, response) => {
  const requestUrl = request.url ?? "/";
  if (requestUrl === "/") {
    response.writeHead(200, { "Content-Type": "text/html", "Cache-Control": "no-store" });
    response.end("<!doctype html><title>Core cache test</title>");
  } else if (requestUrl === "/worker.js") {
    response.writeHead(200, { "Content-Type": "text/javascript", "Cache-Control": "no-store" });
    response.end(bindings);
  } else if (/^\/editor\.core\.wasm(?:\.gz\.bin)?\?/u.test(requestUrl)) {
    counts.set(requestUrl, (counts.get(requestUrl) ?? 0) + 1);
    const scenario = scenarios.find(row => row.request === requestUrl);
    const bytes = Buffer.from(scenario?.source ?? fixture.source, "hex");
    const compressed = new URL(requestUrl, "http://127.0.0.1").pathname.endsWith(".gz.bin");
    response.writeHead(200, { "Content-Type": compressed ? "application/octet-stream" : "application/wasm", "Cache-Control": scenario?.cacheControl ?? "max-age=0, must-revalidate" });
    response.end(compressed ? gzipSync(bytes) : bytes);
  } else {
    response.writeHead(404);
    response.end();
  }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const address = server.address();
assert(address && typeof address !== "string");
try {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(`http://127.0.0.1:${address.port}/`);
    const compile = (request: string) => page.evaluate(path => new Promise<string>(resolve => {
      const worker = new Worker("/worker.js");
      worker.onmessage = event => { worker.terminate(); resolve(String(event.data)); };
      worker.onerror = event => { worker.terminate(); resolve(event.message); };
      worker.postMessage(location.origin + path);
    }), request);
    for (const { request } of scenarios) {
      assert.equal(await compile(request), "ready", request);
      await page.reload();
      assert.equal(await compile(request), "ready", request);
    }
    for (const row of scenarios) {
      assert.equal(counts.get(row.request), row.requests, row.request);
    }
  } finally {
    await browser.close();
  }
} finally {
  server.closeAllConnections();
  await new Promise<void>(resolve => server.close(() => resolve()));
}
