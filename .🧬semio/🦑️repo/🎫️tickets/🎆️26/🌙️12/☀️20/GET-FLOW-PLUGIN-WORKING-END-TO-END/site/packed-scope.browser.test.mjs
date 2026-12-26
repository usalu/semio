import assert from "node:assert/strict";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { test } from "node:test";
import { chromium } from "playwright";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/🔣️.json", import.meta.url), "utf8"));

test("dedicated worker names identify pages without changing the script URL", { timeout: 20_000 }, async () => {
  const requests = [];
  const server = createServer((request, response) => {
    requests.push(request.url);
    if (request.url === "/worker.js") response.writeHead(200, { "content-type": "text/javascript", "cache-control": "public,max-age=3600" }).end("postMessage({ name: self.name, url: self.location.href })");
    else response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html>");
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  try {
    const browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    try {
      const context = await browser.newContext();
      const origin = `http://127.0.0.1:${server.address().port}`;
      const pages = await Promise.all(fixture.scopes.map(() => context.newPage()));
      await Promise.all(pages.map((page) => page.goto(origin)));
      const seen = await Promise.all(pages.map((page, index) => page.evaluate((name) => new Promise((resolve, reject) => {
        const worker = new Worker("/worker.js", { name });
        worker.onmessage = (event) => { resolve(event.data); worker.terminate(); };
        worker.onerror = reject;
      }), fixture.scopes[index])));
      assert.deepEqual(seen.map((row) => row.name), fixture.scopes);
      assert.deepEqual(seen.map((row) => new URL(row.url).pathname), ["/worker.js", "/worker.js"]);
      assert.ok(requests.filter((path) => path.startsWith("/worker.js")).every((path) => path === "/worker.js"));
    } finally { await browser.close(); }
  } finally { server.closeAllConnections(); server.close(); }
});
