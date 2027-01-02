import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [drawBrowser, module] = process.argv.slice(2);
const require = createRequire(pathToFileURL(resolve(drawBrowser, "🧭️journeys.mjs")));
const { chromium, webkit } = require("playwright");
const body = Buffer.from("A pinned Draw release asset");
const moduleBytes = await readFile(module);
const digest = createHash("sha256").update(body).digest("hex");
for (const engine of [chromium, webkit]) {
  const transfers = [];
  let started;
  let disconnected = false;
  const first = new Promise(resolve => { started = resolve; });
  const server = createServer((request, response) => {
    if (request.url === "/fill.mjs") {
      response.writeHead(200, { "content-type": "text/javascript" });
      response.end(moduleBytes);
    } else if (request.url === "/probe.js") {
      transfers.push(request.url);
      if (transfers.length === 1) {
        response.on("close", () => { disconnected = true; });
        started();
      } else {
        response.writeHead(200, { "content-length": body.length });
        response.end(body);
      }
    } else response.end("<!doctype html><title>Offline priority probe</title>");
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  let browser;
  try {
    browser = await engine.launch();
    const page = await browser.newPage();
    await page.goto("http://127.0.0.1:" + server.address().port);
    await page.evaluate(async ({ bytes, digest }) => {
      const { fillReleaseV1 } = await import("/fill.mjs");
      const store = await caches.open("draw-verified-priority");
      const priorities = [];
      const transport = {
        store, base: location.href, flights: new Map(),
        fetchFile: (url, options) => { priorities.push(options.priority); return fetch(url, options); },
      };
      const spec = { files: [{ path: "probe.js", bytes, sha256: digest }] };
      window.drawPriority = { transfer: fillReleaseV1(spec, { ...transport, priority: "low" }), fillReleaseV1, spec, transport, priorities };
    }, { bytes: body.length, digest });
    await Promise.race([first, new Promise((_, reject) => {
      const limit = setTimeout(() => reject(Error("Background transfer did not start")), 8000);
      limit.unref();
    })]);
    const measured = await page.evaluate(async () => {
      const { fillReleaseV1, priorities, spec, transport, transfer } = window.drawPriority;
      let published;
      await Promise.all([
        transfer,
        fillReleaseV1(spec, { ...transport, onAvailable: (_file, fresh) => { published = fresh().text(); } }),
      ]);
      const hit = await transport.store.match(new URL("__semio/" + spec.files[0].sha256 + "/" + spec.files[0].bytes, location.href));
      return { priorities, published: await published, cached: await hit.text() };
    });
    assert.deepEqual(measured, { priorities: ["low", "auto"], published: body.toString(), cached: body.toString() });
    assert.equal(transfers.length, 2);
    assert.equal(disconnected, true, "The stalled background connection must close");
    console.log(engine.name(), JSON.stringify({ ...measured, requests: transfers.length, disconnected }));
  } finally {
    await browser?.close();
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
}
