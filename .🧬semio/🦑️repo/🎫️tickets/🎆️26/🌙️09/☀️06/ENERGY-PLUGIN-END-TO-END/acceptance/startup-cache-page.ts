import {strict as assert} from "node:assert";
import {mkdirSync, mkdtempSync, rmSync} from "node:fs";
import {join, resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {browserHome} from "./browser-home.ts";
import cacheLaw from "./release-cache-stream.fixture.json";
import {writeStaticSiteStorageWorker} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {fetchFirst} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/page-start.js";
import texts from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/texts.json";
import law from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const engine = process.argv[2];
assert(engine === undefined || engine === "chromium" || engine === "firefox" || engine === "webkit", "Expected a managed browser engine");
const generated = join(import.meta.dir, "..", "🗑️generated");
mkdirSync(generated, {recursive: true});
const directory = mkdtempSync(join(generated, "startup-cache-"));
const success = "Passed: partial cache fetched one missing asset and full cache fetched none";
const fixture = law.startupCache;
const page = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Release startup cache</title><h1>Release startup cache</h1><p role="status">Checking</p><main data-semio-os-ready></main><script type="module">
const status = document.querySelector('[role="status"]');
const fixture = ${JSON.stringify(fixture)};
try {
  const ready = navigator.serviceWorker.controller ? Promise.resolve() : new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("Worker did not control the test page")), 5000);
    navigator.serviceWorker.addEventListener("controllerchange", () => {clearTimeout(timer); resolve();}, {once:true});
  });
  await navigator.serviceWorker.register("/storage-worker.js");
  await ready;
  if (new URL(location.href).searchParams.has("cancel-wait")) {
    status.textContent = "Worker ready";
  } else {
    const cache = await caches.open("semio-site-release");
    await Promise.all(fixture.stored.map(path => cache.put(path, new Response("a"))));
    const requests = [];
    const fetchAsset = window.fetch.bind(window);
    window.fetch = (input, options) => {requests.push(input); return fetchAsset(input, options);};
    const start = () => (${fetchFirst})(window, ${JSON.stringify(texts.page.loading)}, ["en"], true, fixture.paths.map(path => ({path, size: 1, wire: 1})));
    (await start())();
    if (JSON.stringify(requests) !== JSON.stringify(fixture.downloads)) throw new Error("Partial-cache reads " + JSON.stringify(requests));
    for (let attempt = 0; attempt < 100 && !await cache.match(fixture.downloads[0]); attempt++) await new Promise(resolve => setTimeout(resolve, 20));
    if (!await cache.match(fixture.downloads[0])) throw new Error("Fetched chunk was not retained");
    requests.length = 0;
    (await start())();
    if (requests.length) throw new Error("Warm-cache reads " + JSON.stringify(requests));
    status.textContent = ${JSON.stringify(success)};
  }
} catch (error) {
  status.textContent = "Failed: " + error.message;
}
</script>`;
await writeStaticSiteStorageWorker(directory, {trees: [fixture.tree, "/🧶️bundles.abcdef1234567890/"], large: fixture.large}, page);
const stalled = fixture.tree + cacheLaw.cancelledWait.asset;
const downloadId = cacheLaw.cancelledWait.download;
const originStarted = Promise.withResolvers<void>();
const originFinished = Promise.withResolvers<void>();
let stalledRequests = 0;
let downloads = 0;
const server = Bun.serve({hostname:"127.0.0.1", port:0, async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  if (path === "/") return new Response(page, {headers: {"content-type": "text/html; charset=utf-8"}});
  if (path === "/storage-worker.js") return new Response(Bun.file(join(directory, "storage-worker.js")), {headers: {"content-type": "text/javascript"}});
  if (path === stalled) {
    stalledRequests++;
    originStarted.resolve();
    await originFinished.promise;
    return new Response(cacheLaw.assets[0].body);
  }
  if (fixture.downloads.includes(path)) { downloads++; return new Response("a"); }
  return new Response("Unexpected asset", {status: 404});
}});
if (!engine) console.log(server.url.href);
else {
  try {
    const playwright = await loadPlaywrightV1(resolve(import.meta.dirname, "../../../../../../../.."));
    const home = browserHome(engine, generated);
    try {
      const browser = await playwright[engine].launch({headless: true, ...(home ? {env: home.env} : {})});
      try {
        const context = await browser.newContext();
        const tab = await context.newPage();
        await tab.goto(server.url.href);
        const status = tab.getByRole("status");
        await status.filter({hasText: /^(Passed|Failed):/}).waitFor({timeout: 15_000});
        assert.equal(await status.textContent(), success);
        assert.equal(downloads, fixture.downloads.length);
        console.log(engine, success);

        const owner = await context.newPage();
        const waiting = await context.newPage();
        const url = new URL("/?cancel-wait", server.url).href;
        for (const page of [owner, waiting]) {
          await page.goto(url);
          await page.getByRole("status").filter({hasText: "Worker ready"}).waitFor({timeout: 7000});
        }
        const start = (page: typeof owner) => page.evaluate(({path, downloadId}) => {
          if (!navigator.serviceWorker.controller) throw new Error("Release worker did not control the test page");
          document.body.dataset.result = "pending";
          void fetch(path, {headers: {"x-semio-startup": downloadId}}).then(response => response.text()).then(
            body => { document.body.dataset.result = body; },
            () => { document.body.dataset.result = "cancelled"; },
          );
        }, {path: stalled, downloadId});
        await start(owner);
        const limit = setTimeout(() => originStarted.reject(new Error("Owner never reached origin")), 7000);
        try { await originStarted.promise; } finally { clearTimeout(limit); }
        await start(waiting);
        await waiting.evaluate(async downloadId => {
          const controller = navigator.serviceWorker.controller!;
          const {port1, port2} = new MessageChannel();
          try {
            await new Promise<void>((resolve, reject) => {
              const timer = setTimeout(() => reject(new Error("Worker did not answer the release probe")), 5000);
              port1.onmessage = () => { clearTimeout(timer); resolve(); };
              controller.postMessage("semio.release", [port2]);
            });
            controller.postMessage({type: "semio.startup-cancel", downloadId});
          } finally { port1.close(); }
        }, downloadId);
        await waiting.locator('body[data-result="cancelled"]').waitFor({state: "attached", timeout: 7000});
        assert.equal(await owner.locator("body").getAttribute("data-result"), "pending");
        assert.equal(stalledRequests, 1);
        originFinished.resolve();
        const body = cacheLaw.assets[0].body;
        await owner.waitForFunction(expected => document.body.dataset.result === expected, body, {timeout: 7000, polling: 100});
        assert.equal(stalledRequests, 1);
        console.log(engine, "Passed: canceling a waiting tab leaves the shared owner running");
      } finally {
        originFinished.resolve();
        await browser.close();
      }
    } finally {
      await home?.close();
    }
  } finally {
    server.stop(true);
    rmSync(directory, {recursive: true, force: true});
  }
}
