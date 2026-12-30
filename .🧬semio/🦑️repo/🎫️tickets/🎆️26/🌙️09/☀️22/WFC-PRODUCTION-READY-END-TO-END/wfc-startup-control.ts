/** 🧪️ Exercises startup measurement with a local synthetic page and an enabled service worker. */
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { webkit } from "playwright";
import { startStartupMeasure } from "./wfc-startup-metrics.ts";
const html = `<!doctype html><html lang="en"><body><script>
(async () => { await navigator.serviceWorker.register("/sw.js"); await navigator.serviceWorker.ready; await fetch("/payload"); document.body.dataset.ready="yes"; })();
</script></body></html>`;
const sw = `self.addEventListener("install", e => e.waitUntil(self.skipWaiting())); self.addEventListener("activate", e => e.waitUntil(self.clients.claim())); self.addEventListener("fetch", () => {});`;
const server = createServer((request, response) => {
  const path = new URL(request.url ?? "/", "http://localhost").pathname;
  if (path === "/") { response.setHeader("content-type", "text/html"); return response.end(html); }
  if (path === "/sw.js") { response.setHeader("content-type", "text/javascript"); return response.end(sw); }
  if (path === "/payload") { response.setHeader("content-type", "application/octet-stream"); return response.end(Buffer.alloc(4096, 65)); }
  response.writeHead(404).end();
});
await new Promise<void>(done => server.listen(0, "127.0.0.1", done));
const address = server.address(); assert.ok(address && typeof address !== "string");
const origin = `http://127.0.0.1:${address.port}`;
const browser = await webkit.launch({ headless: true });
try {
  for (let fresh = 0; fresh < 2; fresh++) {
    const context = await browser.newContext({ serviceWorkers: "allow" });
    await context.addInitScript(() => { (window as unknown as { prior: string | null }).prior = localStorage.getItem("startup-control"); localStorage.setItem("startup-control", "seen"); });
    const page = await context.newPage();
    try {
      for (const phase of ["cold", "warm"]) {
        const stop = startStartupMeasure(context, origin);
        if (phase === "cold") await page.goto(origin, { waitUntil: "commit" }); else await page.reload({ waitUntil: "commit" });
        await page.waitForSelector("body[data-ready=yes]", { state: "attached", timeout: 10000 });
        const result = await stop(page);
        assert.equal(await page.evaluate(() => (window as unknown as { prior: string | null }).prior), phase === "cold" ? null : "seen");
        assert.ok(result.readyMs > 0);
        assert.ok(result.responses.some(row => new URL(row.url).pathname === "/payload" && row.bodyBytes === 4096));
        assert.equal(result.dropped, 0); assert.equal(result.unavailableSizes, 0);
        assert.ok(result.windowTiming.resources.some(row => new URL(row.name).pathname === "/payload"));
        assert.equal(await page.evaluate(async () => (await navigator.serviceWorker.getRegistrations()).length), 1);
        console.log(JSON.stringify({ fresh, phase, readyMs: result.readyMs, bodies: result.completedResponseBodyBytes, resources: result.responses.length }));
      }
    } finally { await context.close(); }
  }
} finally { await browser.close(); server.closeAllConnections(); await new Promise<void>(done => server.close(() => done())); }
