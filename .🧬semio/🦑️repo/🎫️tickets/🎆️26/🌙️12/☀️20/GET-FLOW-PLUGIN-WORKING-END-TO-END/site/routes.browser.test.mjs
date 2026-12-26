import assert from "node:assert/strict";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { test } from "node:test";
import { chromium } from "playwright";

const source = readFileSync(new URL("./routes.js", import.meta.url), "utf8").replace("/*SITE*/null", '{"files":[]}');
const cases = JSON.parse(readFileSync(new URL("./routes-cases.json", import.meta.url), "utf8"));

test("IndexedDB failures settle and concurrent reservations advance ownership", { timeout: 20_000 }, async () => {
  const server = createServer((request, response) => response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html>"));
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  try {
    const browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    try {
      const page = await browser.newPage();
      await page.goto(`http://127.0.0.1:${server.address().port}/`);
      await page.addScriptTag({ content: source });
      const result = await page.evaluate(async (fixture) => {
        const address = '/semio-backbone?uri=' + encodeURIComponent(fixture.uri) + '&documentId=' + fixture.documentId;
        const reserve = '/semio-backbone/canonical-bootstrap/reserve?uri=' + encodeURIComponent(fixture.uri) + '&documentId=' + fixture.documentId;
        const response = await Promise.all(Array.from({ length: fixture.reservations }, () => fetch(reserve, { method: 'POST', body: JSON.stringify({ aggregateSha256: fixture.aggregateSha256 }) })));
        const owners = await Promise.all(response.map((item) => item.json()));
        const original = IDBObjectStore.prototype.get;
        const errors = [];
        addEventListener('unhandledrejection', (event) => { errors.push(String(event.reason)); event.preventDefault(); });
        IDBObjectStore.prototype.get = function () { throw new Error(fixture.readFailure); };
        const failed = await Promise.race([fetch(address).then((item) => ({ status: item.status, body: item.text() })), new Promise((resolve) => setTimeout(() => resolve({ status: 'timeout' }), 1000))]);
        if (failed.body) failed.body = await failed.body;
        IDBObjectStore.prototype.get = original;
        await new Promise((resolve) => setTimeout(resolve, 50));
        return { statuses: response.map((item) => item.status), owners, failed, errors };
      }, cases);
      assert.deepEqual(result.statuses, [201, 201]);
      assert.deepEqual(result.owners.map((owner) => owner.epoch).sort(), [1, 2]);
      assert.equal(result.failed.status, cases.failureStatus);
      assert.match(result.failed.body, new RegExp(cases.readFailure));
      assert.deepEqual(result.errors, []);
    } finally { await browser.close(); }
  } finally { server.closeAllConnections(); server.close(); }
});
