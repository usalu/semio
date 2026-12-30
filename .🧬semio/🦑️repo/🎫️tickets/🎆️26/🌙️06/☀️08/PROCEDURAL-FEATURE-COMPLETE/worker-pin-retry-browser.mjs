import assert from "node:assert/strict";
import { chromium } from "@playwright/test";

const owner = "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🌐️browser";
const compile = async (entry) => {
  const result = await Bun.build({ entrypoints: [owner + "/" + entry], target: "browser", write: false });
  assert(result.success, result.logs.map(String).join("\n"));
  return result.outputs[0].text();
};
const [ports, client] = await Promise.all([compile("🟦️.ts"), compile("🛰️worker.ts")]);
const identity = "a".repeat(64);
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const { pathname, host } = new URL(request.url);
  const code = pathname === "/ports.js" ? ports : pathname === "/client.js" ? client : pathname === "/sw.js" ? `
    let pins = 0;
    self.addEventListener("install", (event) => event.waitUntil(self.skipWaiting()));
    self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
    self.addEventListener("message", (event) => {
      if (event.data.type === "build") {
        event.ports[0].postMessage({type: ++pins === 1 ? "refused" : "build-pinned", build: event.data.build});
      }
    });
  ` : undefined;
  if (code) return new Response(code, { headers: { "content-type": "text/javascript" } });
  if (decodeURIComponent(pathname).endsWith("site.json")) return Response.json({
    schemaVersion: 1,
    host,
    appChannel: 28,
    editors: ["a"],
    components: [{ id: "engine", directory: "components/engine" }],
    firstLoad: { a: ["components/engine/start.wasm"] },
    files: [{ path: "components/engine/start.wasm", bytes: 1 }],
    build: "pin-retry",
    pageIdentity: identity,
  });
  return new Response("<!doctype html>", { headers: { "content-type": "text/html" } });
} });
let browser;
try {
  browser = await chromium.launch({ headless: true });
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const result = await page.evaluate(async (pageIdentity) => {
    const [{ browserDownloadPorts }, { announceWorker }] = await Promise.all([import("/ports.js"), import("/client.js")]);
    const cache = await caches.open("procedural-site:pin-retry");
    await cache.put("/components/engine/start.wasm", new Response("a"));
    let attempts = 0;
    const ports = browserDownloadPorts({ base: location.href, host: location.host, appChannel: 28, pageIdentity,
      variants: ["a"], caches, fetch,
      worker: (build) => { attempts++; return announceWorker(navigator.serviceWorker, build); },
    });
    const before = (await ports.inspect()).a?.ready;
    const after = await Promise.all([ports.inspect(), ports.inspect()]);
    navigator.serviceWorker.register = () => new Promise(() => {});
    const activeWhileRegistrationPending = await announceWorker(navigator.serviceWorker, "pin-retry", 500).then(() => true, () => false);
    return { before, after: after.map((result) => result.a?.ready), attempts, activeWhileRegistrationPending };
  }, identity);
  assert.deepEqual(result, { before: false, after: [true, true], attempts: 2, activeWhileRegistrationPending: true });
  console.log(JSON.stringify(result));
} finally {
  await browser?.close();
  server.stop(true);
}
