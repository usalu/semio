import assert from "node:assert/strict";
import { resolve } from "node:path";
import { PLUGIN_WORKER_CAPABILITY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";

process.env.PLAYWRIGHT_BROWSERS_PATH = resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const engine = process.argv[2] === "webkit" ? "webkit" : "chromium";
const { chromium, webkit } = await import("playwright");
const entry = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts");
const build = await Bun.build({ entrypoints: [entry], format: "esm", target: "browser" });
assert.ok(build.success, String(build.logs));
const payload = await build.outputs[0]!.text();
const worker = (ack: boolean) => `self.addEventListener("install", event => event.waitUntil(self.skipWaiting()));
self.addEventListener("activate", event => event.waitUntil(self.clients.claim()));
self.addEventListener("message", event => {
  if (event.data === ${JSON.stringify(PLUGIN_WORKER_CAPABILITY_V1)}) event.ports[0]?.postMessage(${ack});
});`;
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const { pathname } = new URL(request.url);
  if (pathname === "/capability.js") return new Response(payload, { headers: { "content-type": "application/javascript" } });
  if (pathname === "/wfc-worker.js" || pathname === "/other-worker.js") return new Response(worker(pathname === "/wfc-worker.js"), { headers: { "content-type": "application/javascript" } });
  return new Response('<!doctype html><title>Worker capability probe</title>', { headers: { "content-type": "text/html" } });
} });
const browser = await (engine === "webkit" ? webkit : chromium).launch({ headless: true });
try {
  const origin = `http://127.0.0.1:${server.port}`;
  const context = await browser.newContext(), fresh = await context.newPage();
  await fresh.goto(origin);
  const controlled = await fresh.evaluate(async () => {
    const { ensurePluginWorkerV1 } = await import("/capability.js");
    await ensurePluginWorkerV1(navigator.serviceWorker, "/wfc-worker.js", 3000);
    return new URL(navigator.serviceWorker.controller!.scriptURL).pathname;
  });
  assert.equal(controlled, "/wfc-worker.js");
  await context.close();

  const occupied = await browser.newContext(), page = await occupied.newPage();
  await page.goto(origin);
  await page.evaluate(() => navigator.serviceWorker.register("/other-worker.js", { type: "module", scope: "/" }).then(() => undefined));
  await page.waitForFunction(() => navigator.serviceWorker.controller?.scriptURL.endsWith("/other-worker.js"), { timeout: 5000 });
  const result = await page.evaluate(async () => {
    const { ensurePluginWorkerV1 } = await import("/capability.js");
    let refusal = "";
    try { await ensurePluginWorkerV1(navigator.serviceWorker, "/wfc-worker.js", 150); }
    catch (error) { refusal = (error as Error).message; }
    return { refusal, controller: new URL(navigator.serviceWorker.controller!.scriptURL).pathname, registrations: (await navigator.serviceWorker.getRegistrations()).length };
  });
  assert.match(result.refusal, /did not take control/u);
  assert.deepEqual({ ...result, refusal: undefined }, { refusal: undefined, controller: "/other-worker.js", registrations: 1 });
  console.log(JSON.stringify({ engine, fresh: controlled, retained: result.controller, refused: true }));
  await occupied.close();
} finally {
  await browser.close();
  server.stop(true);
}
