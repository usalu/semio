/** 🌐️ Exercises the release pin through real browser network responses. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";
import { test } from "node:test";
import { chromium, webkit } from "playwright";
import shellFaults from "./pages-launch-documents-jan01.json" with { type: "json" };
import { navigatePagesReleaseV1, observePagesUpgradeV1, preflightPagesPinV1, reloadPagesReleaseV1 } from "./pages-smoke-pin-dec30.mjs";

import { pinnedNavigationV1, validateReleasePinV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔒️release-pin.mjs";

const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
const entry = "assets/draw.js";
const version = "a".repeat(64);
const original = 'document.title = "Draw original";';
const substituted = original.replace("original", "modified");
const html = `<!doctype html><meta charset="utf-8"><p>pinned</p><script type="module" src="/${entry}"></script><script>void fetch("/semio-release.json").then(response => response.json());</script>`;
const files = [["index.html", html], [entry, original]].map(([path, body]) => ({
  path, bytes: Buffer.byteLength(body), sha256: hash(body),
}));
const manifest = JSON.stringify({ schema: "semio.release/v1", kind: "release", version, entry, files });

const worker = `
let modified = false;
self.addEventListener("install", event => event.waitUntil(self.skipWaiting()));
self.addEventListener("activate", event => event.waitUntil(self.clients.claim()));
self.addEventListener("message", event => {
 modified = true;
 event.ports[0].postMessage("modified");
});
self.addEventListener("fetch", event => {
 const path = new URL(event.request.url).pathname;
 const sites = ${JSON.stringify({
  "/": [html, "text/html"],
  "/semio-release.json": [manifest, "application/json"],
  ["/" + entry]: [original, "application/javascript"],
 })};
 const file = sites[path];
 if (!file) return;
 const body = modified && path === "/${entry}" ? ${JSON.stringify(substituted)} : file[0];
 event.respondWith(new Response(body, { headers: { "Content-Type": file[1] } }));
});
`;

for (const engine of [chromium, webkit]) {
  test(`${engine.name()} pins the launching document and ignores pre-reload requests`, { timeout: 25000 }, async (context) => {
    const { signal } = context;
    let source = original, status = 200, shell = html, servedManifest = manifest;
    const requests = [];
    const server = createServer((request, response) => {
      requests.push(request.url);
      if (request.url === "/" && status === 302) return response.writeHead(302, { Location: "/index.html" }).end();
      const file = {
        "/": ["text/html", shell],
        "/index.html": ["text/html", shell],
        "/semio-release.json": ["application/json", servedManifest],
        "/sw.js": ["application/javascript", worker],
        ["/" + entry]: ["application/javascript", source],
      }[request.url];
      if (!file) return response.writeHead(404).end();
      response.writeHead(request.url === "/" ? status : 200, { "Content-Type": file[0], "Cache-Control": "no-store", "Content-Length": Buffer.byteLength(file[1]) }).end(file[1]);
    });
    let browser;
    const abort = () => {
      console.error(`HTTP requests observed: ${requests.join(", ") || "none"}`);
      void browser?.close().catch(() => undefined);
    };
    signal.addEventListener("abort", abort, { once: true });
    try {
      server.listen(0, "127.0.0.1");
      await once(server, "listening");
      const origin = `http://127.0.0.1:${server.address().port}/`;
      const pin = await preflightPagesPinV1(origin, version, fetch, { manifestSha256: hash(manifest) });
      browser = await engine.launch({ timeout: 12000, ...(engine === chromium ? { channel: "chrome" } : {}) });
      const browserContext = await browser.newContext();
      const page = await browserContext.newPage();
      page.on("pageerror", (error) => context.diagnostic(error.message));
      const loaded = await navigatePagesReleaseV1(page, origin, pin, "cold");
      assert.deepEqual(loaded.manifest, JSON.parse(manifest));
      assert.equal(await page.title(), "Draw original");
      source = substituted;
      await assert.rejects(navigatePagesReleaseV1(page, origin, pin, "reload"), /reload.*entry digest changed/);
      assert.equal(await page.title(), "Draw modified");
      source = original;
      for (const row of shellFaults) {
        status = row.status;
        shell = row.body === "substituted" ? html.replace("pinned", "forged") : html;
        assert.equal(Buffer.byteLength(shell), Buffer.byteLength(html));
        const rejectedPage = await browserContext.newPage();
        try { await assert.rejects(navigatePagesReleaseV1(rejectedPage, origin, pin, row.id), new RegExp(row.error, "u")); }
        finally { await rejectedPage.close(); }
      }
      status = 200;
      await navigatePagesReleaseV1(page, origin, pin, "before upgrade");
      const old = JSON.parse(manifest);
      old.version = "b".repeat(64);
      await observePagesUpgradeV1(page, origin, pin, async () => {
        servedManifest = JSON.stringify(old);
        source = substituted;
        await page.evaluate(async () => {
          await Promise.all([
            fetch("/semio-release.json").then(response => response.json()),
            fetch("/assets/draw.js").then(response => response.text()),
          ]);
        });
        servedManifest = manifest;
        source = original;
        await page.evaluate(() => { setTimeout(() => location.reload(), 0); });
      });
      assert.equal(await page.title(), "Draw original");
      const manifestUrl = new URL("semio-release.json", origin).href;
      await pinnedNavigationV1(page, manifestUrl, pin, validateReleasePinV1, async () => {
        servedManifest = JSON.stringify(old);
        source = substituted;
        await page.evaluate(async () => {
          await Promise.all([
            fetch("/semio-release.json").then(response => response.json()),
            fetch("/assets/draw.js").then(response => response.text()),
          ]);
        });
        servedManifest = manifest;
        source = original;
        return page.reload({ waitUntil: "domcontentloaded" });
      });
      source = substituted;
      await assert.rejects(pinnedNavigationV1(page, manifestUrl, pin, validateReleasePinV1,
        () => page.reload({ waitUntil: "domcontentloaded" })), /entry digest changed/);
      source = original;
      await reloadPagesReleaseV1(page, origin, pin, "restore");
      await page.evaluate(async () => {
        await navigator.serviceWorker.register("/sw.js");
        await navigator.serviceWorker.ready;
        if (!navigator.serviceWorker.controller) {
          await new Promise(resolve => navigator.serviceWorker.addEventListener("controllerchange", resolve, { once: true }));
        }
      });
      await browserContext.setOffline(true);
      const offline = await reloadPagesReleaseV1(page, origin, pin, "offline-restore");
      assert.deepEqual(offline.manifest, JSON.parse(manifest));
      assert.equal(await page.title(), "Draw original");
      await page.evaluate(() => new Promise(resolve => {
        const channel = new MessageChannel();
        channel.port1.onmessage = resolve;
        navigator.serviceWorker.controller.postMessage("modified", [channel.port2]);
      }));
      await assert.rejects(reloadPagesReleaseV1(page, origin, pin, "offline-after-eviction"), /offline-after-eviction.*entry digest changed/);
    } finally {
      signal.removeEventListener("abort", abort);
      try { await browser?.close(); } finally { server.close(); }
    }
  });
}
