import assert from "node:assert/strict";
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { PLUGIN_MODULE_WORKER_CAPABILITY_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";

const bundle = await Bun.build({ entrypoints: [fileURLToPath(new URL("./module-worker-browser-entry.ts", import.meta.url))], target: "browser" });
assert.ok(bundle.success, bundle.logs.join("\n"));
const worker = (capable: boolean) => `self.addEventListener("install", event => event.waitUntil(self.skipWaiting()));
self.addEventListener("activate", event => event.waitUntil(self.clients.claim()));
self.addEventListener("message", event => {
  if (event.data === ${JSON.stringify(PLUGIN_MODULE_WORKER_CAPABILITY_V1)}) event.ports[0]?.postMessage(${capable});
});`;
const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch(request) {
  const path = new URL(request.url).pathname;
  if (path === "/probe.js") return new Response(bundle.outputs[0]);
  if (path === "/module-worker.js" || path === "/foreign-worker.js") return new Response(worker(path === "/module-worker.js"), { headers: { "content-type": "text/javascript" } });
  return new Response('<!doctype html><meta charset=utf-8><title>Plugin worker witness</title><script type=module src=/probe.js></script>', { headers: { "content-type": "text/html; charset=utf-8" } });
} });
const browser = await chromium.launch();
try {
  const first = await browser.newPage();
  await first.goto(server.url.href);
  await first.waitForFunction(() => "exerciseWorker" in globalThis);
  const admit = (page: typeof first) => page.evaluate(() => (globalThis as unknown as {exerciseWorker(url: string): Promise<boolean>}).exerciseWorker("/module-worker.js"));
  assert.equal(await admit(first), true);
  assert.equal(await admit(first), true);
  await first.close();

  const second = await browser.newPage();
  await second.goto(server.url.href);
  await second.waitForFunction(() => "exerciseWorker" in globalThis);
  await second.evaluate(async () => {
    await navigator.serviceWorker.register("/foreign-worker.js");
    await navigator.serviceWorker.ready;
  });
  await second.waitForFunction(() => navigator.serviceWorker.controller?.scriptURL.endsWith("/foreign-worker.js"));
  await assert.rejects(admit(second), /cannot serve verified plugin modules/u);
  assert.ok(await second.evaluate(() => navigator.serviceWorker.controller?.scriptURL.endsWith("/foreign-worker.js")));
  await second.close();
  console.log(JSON.stringify({ fresh: true, repeat: true, rejectedForeign: true, preservedForeign: true }));
} finally {
  await browser.close();
  server.stop(true);
}
