/** 🌐️ Counts transfers from cold HEAD probes through the real Draw service worker. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { chromium, webkit } from "playwright";

const distribution = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/", import.meta.url);
const fixture = JSON.parse(await readFile(new URL("📴️offline/🧪️tests/head-metadata.json", distribution), "utf8"));
const fill = (await readFile(new URL("🪣️fill/🟨️.js", distribution), "utf8")).replace("export async", "async");
const worker = await readFile(new URL("📴️offline/🟨️.js", distribution), "utf8");
const manifestPath = fixture.manifest.path;
const html = Buffer.from("<!doctype html><meta charset=utf-8><title>Draw HEAD probe</title>");
const body = Buffer.alloc(fixture.fixed.bytes, 73);
const decoded = Buffer.from(fixture.alternate.source);
const compressed = gzipSync(decoded);
const digest = value => createHash("sha256").update(value).digest("hex");
const item = (path, body, extra) => ({ path, bytes: body.length, sha256: digest(body), ...extra });
const files = [
  item("index.html", html, { start: true }),
  item(fixture.fixed.path, body),
  item(fixture.alternate.path, compressed, { content: { bytes: decoded.length, sha256: digest(decoded) } }),
];
const manifest = { kind: "release", schema: "semio.release/v1", version: digest("head fixture"), files };
const source = Buffer.from("const RELEASE = " + JSON.stringify(manifest) + ";\n" + fill + "\n" + worker);

for (const engine of [chromium, webkit]) {
  test(`${engine.name()} serves pinned HEAD metadata without a payload transfer or cache write`, { timeout: 20000 }, async () => {
    const requests = [];
    let corrupt = false;
    const prefix = "/drawing/";
    const server = createServer((request, response) => {
      const path = new URL(request.url, "http://localhost/").pathname.slice(prefix.length);
      const send = (mime, bytes) => response.writeHead(200, {
        "Content-Type": mime, "Content-Length": bytes.length, "Cache-Control": "no-store",
      }).end(bytes);
      if (!path || path === "index.html") return send("text/html", html);
      if (path === "semio-offline.js") return send("application/javascript", source);
      if (path === fixture.fixed.path || path === fixture.alternate.path) {
        const bytes = path === fixture.fixed.path ? body : corrupt ? Buffer.alloc(compressed.length, 88) : compressed;
        requests.push({ path, method: request.method, bytes: bytes.length });
        return send("application/octet-stream", bytes);
      }
      return response.writeHead(404).end();
    });
    let browser;
    try {
      server.listen(0, "127.0.0.1");
      await once(server, "listening");
      browser = await engine.launch({ timeout: 12000, ...(engine === chromium ? { channel: "chrome" } : {}) });
      const page = await browser.newPage();
      await page.goto(`http://127.0.0.1:${server.address().port}${prefix}`);
      await page.evaluate(async () => {
        await navigator.serviceWorker.register("./semio-offline.js");
        await navigator.serviceWorker.ready;
      });
      await page.waitForFunction(() => !!navigator.serviceWorker.controller, undefined, { timeout: 7000 });
      const probe = (path, method, range) => page.evaluate(async ({ path, method, range }) => {
        try {
          const response = await fetch(path, { method, headers: range ? { range } : {} });
          return { status: response.status, length: response.headers.get("content-length"),
            mime: response.headers.get("content-type"), ranges: response.headers.get("accept-ranges"),
            body: (await response.arrayBuffer()).byteLength };
        } catch { return { networkError: true }; }
      }, { path, method, range });
      const cached = async () => page.evaluate(async paths => {
        const store = await caches.open("semio-content-v2");
        return Promise.all(paths.map(async keys => (await Promise.all(keys.map(key => store.match(key)))).some(Boolean)));
      }, files.slice(1).map(file => [file, file.content].filter(Boolean).map(representation => `./__semio/${representation.sha256}/${representation.bytes}`)));
      assert.deepEqual(await probe(fixture.fixed.path, "HEAD", "bytes=0-3"), { status: 200, length: String(body.length), mime: fixture.fixed.mime, ranges: "bytes", body: 0 });
      assert.deepEqual(await probe(fixture.alternate.path, "HEAD"), { status: 200, length: null, mime: fixture.alternate.mime, ranges: null, body: 0 });
      assert.deepEqual(requests, []);
      assert.deepEqual(await probe(manifestPath, "HEAD"), { status: 200, length: null, mime: fixture.manifest.mime, ranges: null, body: 0 });
      assert.deepEqual(await cached(), [false, false]);
      await page.context().setOffline(true);
      assert.equal((await probe(fixture.fixed.path, "HEAD")).status, 200);
      assert.deepEqual(await probe(fixture.fixed.path, "GET"), { networkError: true });
      await page.context().setOffline(false);
      assert.equal((await probe(fixture.fixed.path, "GET")).body, body.length);
      corrupt = true;
      assert.deepEqual(await probe(fixture.alternate.path, "GET"), { networkError: true });
      assert.deepEqual(await cached(), [true, false]);
      assert.deepEqual(requests.map(request => request.method), ["GET", "GET"]);
    } finally {
      try { await browser?.close(); } finally { server.close(); }
    }
  });
}
