import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { chromium } from "@playwright/test";
import ts from "typescript";

const site = resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site");
const worker = await readFile(resolve(site, "🛰️worker/🟨️.js"), "utf8");
const announcement = ts.transpileModule(await readFile(resolve(site, "⬇️download/🌐️browser/🛰️worker.ts"), "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ESNext },
}).outputText;
let release;
const permitListing = new Promise((done) => { release = done; });
let requestListing;
const listingRequested = new Promise((done) => { requestListing = done; });
const server = createServer(async (request, response) => {
  const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
  if (path === "/🔣️site.json") {
    requestListing();
    await permitListing;
    response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify({ build: "latest-build", files: [] }));
  } else if (path === "/sw.js" || path === "/announcement.js") {
    response.writeHead(200, { "content-type": "text/javascript" }).end(path === "/sw.js" ? worker : announcement);
  } else if (path === "/") {
    response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><meta charset=utf-8><title>Pin test</title>");
  } else {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
let browser;
try {
  browser = await chromium.launch({ downloadsPath: resolve(import.meta.dirname, "🗑️generated", "downloads") });
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  const verify = page.evaluate(async () => {
    const meta = await caches.open("procedural-site-meta");
    const older = await caches.open("procedural-site:older-build");
    const latest = await caches.open("procedural-site:latest-build");
    await Promise.all([
      meta.put("/__current", new Response("latest-build")),
      older.put("/module.js", new Response("older module")),
      latest.put("/module.js", new Response("latest module")),
    ]);
    const { announceWorker } = await import("/announcement.js");
    await announceWorker(navigator.serviceWorker, "older-build");
    const pins = (await meta.keys()).filter(({ url }) => new URL(url).pathname.startsWith("/__pin/"));
    return {
      pinned: await Promise.all(pins.map(async (key) => (await meta.match(key)).text())),
      current: await (await meta.match("/__current")).text(),
      module: await (await fetch("/module.js")).text(),
    };
  });
  const result = await verify;
  assert.deepEqual(result, { pinned: ["older-build"], current: "latest-build", module: "older module" });
  const stop = new AbortController();
  try {
    await Promise.race([listingRequested, delay(3000, undefined, { signal: stop.signal }).then(() => { throw new Error("The worker never requested the latest listing"); })]);
  } finally {
    stop.abort();
  }
  release();
  await context.setOffline(true);
  assert.equal(await page.evaluate(async () => (await fetch("/module.js")).text()), "older module");
  console.log("The controlling worker committed the requested pin before returning cached bytes, while listing revalidation was stalled.");
} finally {
  release();
  await browser?.close();
  await new Promise((done) => server.close(done));
}
