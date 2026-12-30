import assert from "node:assert/strict";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = process.cwd(), generated = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated", pagePath = `${generated}/etag-fixture.html`;
const fixture = JSON.parse(readFileSync("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🧪️tests/🔣️etag.json", "utf8"));
const modulePath = "/" + encodeURI("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🟦️.ts"), observed = [];
mkdirSync(resolve(generated), { recursive: true }); writeFileSync(resolve(pagePath), "<!doctype html><title>ETag fixture</title>");
let server, browser;
try {
  server = await createServer({ configFile: false, root, logLevel: "silent", server: { host: "127.0.0.1", port: 0 }, plugins: [{ name: "etag-oracle", configureServer(vite) { vite.middlewares.use((request, response, next) => {
    if (!request.url?.startsWith("/etag-asset/")) return next();
    const changed = request.url.includes("changed"), range = request.headers.range, ifRange = request.headers["if-range"];
    observed.push({ changed, range, ifRange });
    if (!range) { response.writeHead(200, { "Content-Length": "7", ETag: fixture.initialTag, "Cache-Control": "no-store" }); response.write(fixture.original.slice(0, fixture.prefixLength)); setTimeout(() => response.destroy(), 100); return; }
    if (changed) { response.writeHead(200, { "Content-Length": "7", ETag: fixture.changedTag, "Cache-Control": "no-store" }); response.end(fixture.replacement); return; }
    response.writeHead(206, { "Content-Length": "4", "Content-Range": "bytes 3-6/7", ETag: fixture.initialTag, "Cache-Control": "no-store" }); response.end(fixture.original.slice(fixture.prefixLength));
  }); } }] }); await server.listen();
  browser = await chromium.launch({ headless: true }); const page = await browser.newPage(); await page.goto(new URL(encodeURI(pagePath), server.resolvedUrls.local[0]).href);
  const outcomes = await page.evaluate(async ({ modulePath, fixture }) => {
    const { downloadFiles } = await import(modulePath);
    const check = async mode => {
      const name = "etag-proof-" + mode, cache = await caches.open(name), completed = location.origin + "/etag-completed", file = location.origin + "/etag-asset/" + mode;
      await cache.put(completed, new Response("keep"));
      try {
        const status = await downloadFiles([{ url: completed, bytes: 4 }, { url: file, bytes: 7 }], { fetch, cache }, () => {}, undefined, { concurrency: 1, pause: async () => {} }).then(() => "stored", () => "refused");
        const stored = await cache.match(file);
        return { outcome: status === "stored" ? await stored?.text() : status, completed: await (await cache.match(completed)).text(), committed: !!stored };
      } finally { await caches.delete(name); }
    };
    return [await check("stable"), await check("changed")];
  }, { modulePath, fixture });
  assert.deepEqual(outcomes, [{ outcome: fixture.original, completed: "keep", committed: true }, { outcome: "refused", completed: "keep", committed: false }]);
  assert.deepEqual(observed.filter(row => row.range).map(({ range, ifRange }) => ({ range, ifRange })), [{ range: "bytes=3-", ifRange: fixture.initialTag }, { range: "bytes=3-", ifRange: fixture.initialTag }]);
  console.log("Chromium HTTP ETag resumption", JSON.stringify(outcomes), JSON.stringify(observed));
} finally { await browser?.close(); await server?.close(); rmSync(resolve(pagePath), { force: true }); }
