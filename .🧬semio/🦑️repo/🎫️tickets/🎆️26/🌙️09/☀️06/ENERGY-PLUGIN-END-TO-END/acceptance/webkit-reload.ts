/** 🧭️ Measures the WebKit startup and reload phases against the same installed Pages worker. */
import {strict as assert} from "node:assert";
import {join, resolve} from "node:path";
import {gzipSync} from "node:zlib";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {boundedCoreInputV1} from "./bounded-core-input.ts";
import {repo} from "./site-context.ts";

const [site, report, experiment] = process.argv.slice(2);
assert.ok(site && report, "Expected the Pages directory and diagnostic report path");
assert.ok(experiment === undefined || experiment === "evict-engine" || experiment === "bounded-engine" || experiment === "retire-before-reload" || experiment === "close-before-reopen", "Unknown WebKit reload experiment");
const {webkit} = await loadPlaywrightV1(repo);
const {server, url} = await serveStaticSite(resolve(site));
if (experiment === "bounded-engine") {
  const release = await Bun.file(join(site, "release.json")).json() as {trees: string[]};
  const pluginTree = release.trees.find(tree => tree.startsWith("/🔌️plugin-modules."));
  assert.ok(pluginTree);
  const shardPath = `${pluginTree}🧵️shard/🟨️shard-worker.js`;
  const source = await Bun.file(join(site, shardPath)).text();
  const call = 'response.body.pipeThrough(new DecompressionStream("gzip"))';
  assert.equal(source.split(call).length, 2, "Expected one gzip decode in the experimental shard");
  const script = source.replace(call, `(${boundedCoreInputV1.toString()})(response.body).pipeThrough(new DecompressionStream("gzip"))`);
  const record = (text: string) => JSON.stringify({path: shardPath, size: Buffer.byteLength(text), wire: gzipSync(text, {level: 6}).length});
  const index = await Bun.file(join(site, "index.html")).text();
  assert.equal(index.split(record(source)).length, 2, "Expected the exact original prefetch accounting record");
  const page = index.replace(record(source), record(script));
  const requests = server.listeners("request");
  server.removeAllListeners("request");
  server.on("request", (request, response) => {
    const path = decodeURIComponent(new URL(request.url ?? "/", url).pathname);
    if (path === shardPath) {
      response.writeHead(200, {"content-type": "text/javascript"});
      response.end(script);
    } else if (path === "/" || path === "/index.html") {
      response.writeHead(200, {"content-type": "text/html; charset=utf-8", "cache-control": "no-store"});
      response.end(page);
    } else for (const handle of requests) handle.call(server, request, response);
  });
}
const host = {cold: new Map<string, number>(), reload: new Map<string, number>()};
const events: {phase: keyof typeof host; name: string; detail: string}[] = [];
let phase: keyof typeof host = "cold";
const classify = (url: string): string => {
  const path = decodeURIComponent(new URL(url, "http://127.0.0.1").pathname);
  if (path === "/") return "index";
  if (path.endsWith(".core.wasm.gz.bin")) return "engine";
  if (path.startsWith("/semio-")) return path;
  if (path.startsWith("/🧶️bundles.")) return "bundle entry or chunk";
  return path;
};
server.prependListener("request", request => {
  const name = classify(request.url ?? "/"), counters = host[phase];
  counters.set(name, (counters.get(name) ?? 0) + 1);
});

const browser = await webkit.launch({headless: true});
try {
  const context = await browser.newContext({locale: "en-GB", viewport: {width: 1440, height: 900}});
  let page = await context.newPage();
  const observe = (observed: typeof page) => {
    observed.on("crash", () => events.push({phase, name: "crash", detail: "The WebKit page process terminated"}));
    observed.on("pageerror", (error: Error) => events.push({phase, name: "error", detail: error.message}));
    observed.on("console", message => {if (message.type() === "error") events.push({phase, name: "console", detail: message.text().slice(0, 500)});});
    observed.on("requestfailed", request => events.push({phase, name: "failed request", detail: `${classify(request.url())} ${request.failure()?.errorText}`}));
    observed.on("response", response => {if (response.status() >= 400) events.push({phase, name: "refused request", detail: `${classify(response.url())} ${response.status()}`});});
  };
  observe(page);
  let mounted = false, reloaded = false;
  try {
    await page.goto(`${url}?plugin=energy`, {waitUntil: "domcontentloaded", timeout: 25_000});
    await page.locator('[data-surface-id*="energy.model.3d"]').first().waitFor({state: "attached", timeout: 35_000});
    mounted = true;
    if (experiment === "evict-engine") {
      const release = await Bun.file(join(site, "release.json")).json() as {large: Record<string, string>};
      const digests = Object.entries(release.large).filter(([path]) => path.includes("/🔋️energy/") && path.endsWith(".core.wasm.gz.bin")).map(([, digest]) => digest);
      assert.ok(digests.length);
      const removed = await page.evaluate(async digests => {
        const cache = await caches.open("semio-site-release");
        return (await Promise.all(digests.map(digest => cache.delete(`/semio-release/${digest}`)))).filter(Boolean).length;
      }, digests);
      events.push({phase, name: "removed cached engine assets", detail: String(removed)});
    }
    if (experiment === "retire-before-reload") {
      await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pagehide", {persisted: false})));
      await page.locator('[data-surface-id*="energy.model.3d"]').first().waitFor({state: "detached", timeout: 5000});
      events.push({phase, name: "retired the first shell", detail: ""});
    }
    phase = "reload";
    if (experiment === "close-before-reopen") {
      await page.close();
      events.push({phase, name: "first page closed", detail: ""});
      page = await context.newPage();
      observe(page);
      await page.goto(`${url}?plugin=energy`, {waitUntil: "commit", timeout: 15_000});
    } else await page.reload({waitUntil: "commit", timeout: 15_000});
    events.push({phase, name: "navigation committed", detail: ""});
    await page.waitForLoadState("domcontentloaded", {timeout: 15_000});
    events.push({phase, name: "DOM loaded", detail: ""});
    await page.locator('[data-surface-id*="energy.model.3d"]').first().waitFor({state: "attached", timeout: 30_000});
    reloaded = true;
  } catch (error) {
    events.push({phase, name: "startup failed", detail: String(error).split("\n")[0]!});
  }
  const state = await Promise.race([page.evaluate(() => ({
    ready: document.documentElement.dataset.semioOsReady,
    failure: document.documentElement.dataset.semioOsError,
    progress: document.getElementById("semio-loading")?.innerText,
    storageControlled: Boolean(navigator.serviceWorker.controller),
  })).catch(() => null), Bun.sleep(2000).then(() => null)]);
  const result = {mounted, reloaded, state, host: {cold: Object.fromEntries(host.cold), reload: Object.fromEntries(host.reload)}, events};
  await Bun.write(report, JSON.stringify(result, null, 2) + "\n");
  console.log(JSON.stringify({mounted, reloaded, state, reloadRequests: result.host.reload, events: events.slice(-10)}));
  assert.ok(reloaded, `The WebKit editor did not reopen. Details in ${report}`);
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
