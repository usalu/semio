import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { chromium } from "playwright";

/** 🧵️ Checks that Chromium exposes a service-worker-served module import from a dedicated worker to the context observer. */
const bridge = "export const result = 'worker module executed';";
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const route = "/plugin-store/generation/bundle/bridge.js";
const coreRoute = "/plugin-store/generation/bundle/component.core.wasm";
const core = [0, 97, 115, 109, 1, 0, 0, 0];
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const javascript = { headers: { "content-type": "text/javascript" } };
    switch (new URL(request.url).pathname) {
      case "/":
        return new Response("<!doctype html><title>Worker response observation</title>", { headers: { "content-type": "text/html" } });
      case "/service.js":
        return new Response(`
          self.addEventListener("activate", event => event.waitUntil(self.clients.claim()));
          self.addEventListener("fetch", event => {
            const path = new URL(event.request.url).pathname;
            if (path === ${JSON.stringify(route)}) event.respondWith(new Response(${JSON.stringify(bridge)}, { headers: { "content-type": "text/javascript" } }));
            if (path === ${JSON.stringify(coreRoute)}) event.respondWith(new Response(new Uint8Array(${JSON.stringify(core)}), { headers: { "content-type": "application/wasm", "content-length": "${core.length}" } }));
          });
        `, javascript);
      case "/shard.js":
        return new Response(`import { result } from ${JSON.stringify(route)}; await WebAssembly.compileStreaming(fetch(${JSON.stringify(coreRoute)})); self.postMessage(result);`, javascript);
      default:
        return new Response(null, { status: 404 });
    }
  },
});
try {
  const browser = await chromium.launch();
  try {
    const context = await browser.newContext();
    const response = context.waitForEvent("response", {
      predicate: (event) => event.url() === new URL(route, server.url).href && event.status() === 200 && event.fromServiceWorker(),
      timeout: 15_000,
    });
    void response.catch(() => undefined);
    const coreResponse = context.waitForEvent("response", {
      predicate: (event) => event.url() === new URL(coreRoute, server.url).href && event.status() === 200 && event.fromServiceWorker(),
      timeout: 15_000,
    });
    void coreResponse.catch(() => undefined);
    const page = await context.newPage();
    await page.goto(server.url.href);
    const value = await page.evaluate(async () => {
      await navigator.serviceWorker.register("/service.js");
      await navigator.serviceWorker.ready;
      if (!navigator.serviceWorker.controller) await new Promise<void>(resolve => navigator.serviceWorker.addEventListener("controllerchange", () => resolve(), { once: true }));
      return new Promise((resolve, reject) => {
        const worker = new Worker("/shard.js", { type: "module" });
        worker.onmessage = event => resolve(event.data);
        worker.onerror = event => { worker.terminate(); reject(new Error(event.message)); };
      });
    });
    assert.equal(value, "worker module executed");
    const observed = await response;
    assert.equal(hash(await observed.body()), hash(bridge));
    const observedCore = await coreResponse;
    assert.equal(Number(observedCore.headers()["content-length"]), core.length);
    console.log("Chromium exposed the executed worker module digest and its WebAssembly response length");
  } finally {
    await browser.close();
  }
} finally {
  server.stop(true);
}
