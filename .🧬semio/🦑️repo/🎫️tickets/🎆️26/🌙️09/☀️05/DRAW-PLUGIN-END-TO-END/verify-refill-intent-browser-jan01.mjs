import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [drawBrowser, workerPath, fixturePath] = process.argv.slice(2);
const require = createRequire(pathToFileURL(resolve(drawBrowser, "🧭️journeys.mjs")));
const { chromium, webkit } = require("playwright");
const script = await readFile(workerPath, "utf8");
const { cases, messages } = JSON.parse(await readFile(fixturePath, "utf8"));
const harness = `
const RELEASE = { files: [] };
let fills = 0;
const pending = new Set();
const register = self.addEventListener.bind(self);
self.addEventListener = (name, handler) => {
  if (name !== "message") return register(name, handler);
  register(name, event => {
    if (event.data.probe === "settled") {
      event.waitUntil(Promise.all([...pending]).then(() => event.ports[0].postMessage("settled")));
      return;
    }
    handler({
      data: event.data,
      source: event.source,
      waitUntil(work) {
        pending.add(work);
        const tracked = work.finally(() => pending.delete(work));
        event.waitUntil(tracked);
      },
    });
    event.ports[0].postMessage("accepted");
  });
};
const fillReleaseV1 = async (_release, options) => {
  if (options.priority !== "low") return;
  await fetch("/fill/" + ++fills);
  options.signal.throwIfAborted();
};
`;

for (const engine of [chromium, webkit]) {
  const browser = await engine.launch();
  try {
    for (const row of cases) {
      const firstFill = Promise.withResolvers();
      const requests = [];
      let releaseFirst;
      const server = createServer((request, response) => {
        if (request.url === "/worker.js") {
          response.writeHead(200, { "content-type": "text/javascript", "cache-control": "no-store" });
          response.end(harness + script);
        } else if (request.url.startsWith("/fill/")) {
          requests.push(request.url);
          if (requests.length === 1) {
            releaseFirst = () => response.end("first");
            firstFill.resolve();
          } else response.end("refill");
        } else {
          response.writeHead(200, { "content-type": "text/html" });
          response.end("<!doctype html><title>Draw offline intent</title>");
        }
      });
      await once(server.listen(0, "127.0.0.1"), "listening");
      const context = await browser.newContext();
      try {
        const tabs = await Promise.all([context.newPage(), context.newPage()]);
        await Promise.all(tabs.map((tab, index) => tab.goto("http://127.0.0.1:" + server.address().port + "/tab" + index)));
        for (const tab of tabs) await tab.evaluate(() => {
          window.notices = [];
          navigator.serviceWorker.addEventListener("message", event => window.notices.push(event.data.type));
        });
        await tabs[0].evaluate(() => navigator.serviceWorker.register("/worker.js"));
        await Promise.all(tabs.map(tab => tab.waitForFunction(() => Boolean(navigator.serviceWorker.controller), undefined, { timeout: 5000 })));
        const send = (tab, message) => tabs[tab].evaluate(data => new Promise(resolve => {
          const { port1, port2 } = new MessageChannel();
          port1.onmessage = event => {
            port1.close();
            resolve(event.data);
          };
          navigator.serviceWorker.controller.postMessage(data, [port2]);
        }), message);
        assert.equal(await send(0, messages.start), "accepted");
        await firstFill.promise;
        for (const [intent, tab] of row.intents) assert.equal(await send(tab, messages[intent]), "accepted");
        releaseFirst();
        assert.equal(await send(0, { probe: "settled" }), "settled");
        await Promise.all(tabs.map(tab => tab.waitForFunction(length => window.notices.length >= length, row.notices.length, { timeout: 5000 })));
        assert.deepEqual(await Promise.all(tabs.map(tab => tab.evaluate(() => window.notices))), tabs.map(() => row.notices));
        assert.deepEqual(requests, Array.from({ length: row.fills }, (_, index) => "/fill/" + (index + 1)));
        console.log(engine.name(), row.name, requests.length, row.notices.join(", "));
      } finally {
        releaseFirst?.();
        await context.close();
        server.closeAllConnections();
        await new Promise(resolve => server.close(resolve));
      }
    }
  } finally { await browser.close(); }
}
