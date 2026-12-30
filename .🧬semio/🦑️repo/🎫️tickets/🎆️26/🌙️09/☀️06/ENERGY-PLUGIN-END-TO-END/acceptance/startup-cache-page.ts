import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {writeStaticSiteStorageWorker} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {fetchFirst} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/page-start.js";
import texts from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/texts.json";
import law from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const directory = join(import.meta.dir, "..", "🗑️generated", "startup-cache");
mkdirSync(directory, {recursive: true});
const fixture = law.startupCache;
const page = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Release startup cache</title><h1>Release startup cache</h1><p role="status">Checking</p><main data-semio-os-ready></main><script type="module">
const status = document.querySelector('[role="status"]');
const fixture = ${JSON.stringify(fixture)};
try {
  const ready = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("Worker did not control the test page")), 5000);
    navigator.serviceWorker.addEventListener("controllerchange", () => {clearTimeout(timer); resolve();}, {once:true});
  });
  await navigator.serviceWorker.register("/storage-worker.js");
  await ready;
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
  status.textContent = "Passed: partial cache fetched one missing asset and full cache fetched none";
} catch (error) {
  status.textContent = "Failed: " + error.message;
}
</script>`;
await writeStaticSiteStorageWorker(directory, {trees: [fixture.tree, "/🧶️bundles.abcdef1234567890/"], large: fixture.large}, page);
const server = Bun.serve({hostname:"127.0.0.1", port:0, fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  if (path === "/") return new Response(page, {headers: {"content-type": "text/html; charset=utf-8"}});
  if (path === "/storage-worker.js") return new Response(Bun.file(join(directory, "storage-worker.js")), {headers: {"content-type": "text/javascript"}});
  if (fixture.downloads.includes(path)) return new Response("a");
  return new Response("Unexpected asset", {status: 404});
}});
console.log(server.url.href);
