import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { PLUGIN_MODULE_STORE_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";
import { WGPU_PLUGIN_STORE_WORKER_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👷️plugin-store-worker/🌐️scope/🟦️.ts";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";

import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { createServer } from "vite";
import { FONT_ASSET } from "@semio-tech/framework-canvas-ts/fonts";
import { createWgpuBrowserConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🟦️.ts";

import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";

issueRepositoryScriptProvidersV1(process.env);
const option = (prefix: string) => Bun.argv.find(arg => arg.startsWith(prefix))?.slice(prefix.length);
const browserExecutable = option("--browser-executable=");
const actualWorker = await readFile(option("--worker=") ?? join(import.meta.dirname, "🗑️generated", "wgpu-managed-plugin-store-worker.js"));
const fixtureRoot = await mkdtemp(join(import.meta.dirname, "🗑️generated", "worker-vite-"));
const workspace = resolve(import.meta.dirname, "../../../../../../..");
const workerRoute = WGPU_PLUGIN_STORE_WORKER_V1.scriptRoute;
const probeRoute = PLUGIN_MODULE_STORE_V1.serveRoute + "/invalid";
const path = (leaf: string) => join(fixtureRoot, leaf);
async function put(leaf: string, value: string | Buffer = "") {
  const target = path(leaf);
  await mkdir(dirname(target), { recursive: true });
  await writeFile(target, value);
}

try {
  await Promise.all([
    put("web/🌐️.html", "<!doctype html><meta charset=utf-8><title>Semio service-worker mount proof</title>"),
    put("compiler/semio-renderer-wgpu-component.js"),
    put("compiler/semio-renderer-wgpu-component_bg.wasm"),
    put("boot/🟨️.js"),
    put("library/🟨️.js"),
    put("frame/🟨️.js"),
    put("store/🟨️.js", actualWorker),
    put(join("fonts", FONT_ASSET)),
    put("activation"),
    mkdir(path("modules")),
    mkdir(path("extensions")),
  ]);
  const config = createWgpuBrowserConfig({
    workspace, root: path("web"), profile: "prototype",
    catalog: { version: 1, targets: [], hosts: [], playgrounds: [] },
    compilerRoot: path("compiler"), moduleRoot: path("modules"), extensionRoot: path("extensions"),
    capturedFontsRoot: path("fonts"), bootRoot: path("boot"), libraryRoot: path("library"),
    workerRoot: path("frame"), pluginStoreWorkerRoot: path("store"), reloadFile: path("activation"),
    assets: [], assetServeMode: "fetch",
  });
  const server = await createServer({
    ...config, configFile: false, cacheDir: path("cache"),
    server: { ...config.server, host: "127.0.0.1", port: 0, hmr: false },
  });
  try {
    const http = server.httpServer;
    assert(http && http.listenerCount("listening") <= http.getMaxListeners(), "Static mounts must share the server’s prewarm listener");
    await server.listen();
    const origin = server.resolvedUrls?.local[0];
    assert(origin);
    const script = new URL(workerRoute, origin);
    const ordinary = await fetch(script);
    assert.equal(ordinary.status, 200);
    assert.equal(ordinary.headers.get("service-worker-allowed"), null);
    assert.match(ordinary.headers.get("content-type") ?? "", /javascript/);
    assert.deepEqual(Buffer.from(await ordinary.arrayBuffer()), actualWorker);
    const registration = await fetch(script, { headers: { "Service-Worker": "script" } });
    assert.equal(registration.headers.get("service-worker-allowed"), "/");
    await registration.body?.cancel();
    const query = await fetch(new URL("?wrong=1", script), { headers: { "Service-Worker": "script" } });
    assert.equal(query.headers.get("service-worker-allowed"), null);
    await query.body?.cancel();
    const miss = await fetch(new URL("./missing.js", script), { headers: { "Service-Worker": "script" } });
    assert.equal(miss.status, 404);
    assert.equal(miss.headers.get("service-worker-allowed"), null);
    await miss.body?.cancel();

    const browser = await launchChromium({ executablePath: browserExecutable, timeout: 10_000 });
    try {
      const page = await browser.newPage();
      const pageResponse = await page.goto(origin, { timeout: 10_000 });
      assert.equal(pageResponse?.status(), 200);
      const result = await page.evaluate(async ({ workerRoute, probeRoute }) => {
        const registration = await navigator.serviceWorker.register(workerRoute, { scope: "/", type: "module" });
        const signal = AbortSignal.timeout(10_000);
        await new Promise<void>((ready, refuse) => {
          if (navigator.serviceWorker.controller) { ready(); return; }
          signal.addEventListener("abort", () => refuse(signal.reason), { once: true });
          navigator.serviceWorker.addEventListener("controllerchange", () => ready(), { once: true, signal });
        });
        const response = await fetch(probeRoute, { signal });
        return { scope: registration.scope, status: response.status, problem: (await response.json()).error };
      }, { workerRoute, probeRoute });
      assert.deepEqual(result, { scope: origin, status: 404, problem: "plugin-module-store.not-a-module-path" });
      console.log("The production WGPU Vite config served exact worker bytes and Chrome registered and intercepted the module route");
    } finally { await browser.close(); }
  } finally { await server.close(); }
} finally { await rm(fixtureRoot, { recursive: true, force: true }); }

setTimeout(() => {
  console.error("WGPU Vite left active resources after closing", process.getActiveResourcesInfo());
  process.exit(1);
}, 3_000).unref();
