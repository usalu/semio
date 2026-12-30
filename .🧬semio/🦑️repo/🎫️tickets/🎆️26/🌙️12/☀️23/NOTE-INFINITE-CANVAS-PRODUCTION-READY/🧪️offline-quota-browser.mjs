/** 🌐️ Exercises quota enforcement on an isolated local worker and document store. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const workerModule = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🌐️static-offline/🟦️.mjs");
const { staticOfflineWorkerV1 } = await import(pathToFileURL(workerModule).href);
const index = "<!doctype html><title>quota probe</title>";
const big = "x".repeat(2 * 1024 * 1024);
const bodies = new Map([["/index.html", index], ["/0-small", "small"], ["/1-big", big]]);
const asset = path => {
  const body = bodies.get(path);
  return { path, bytes: Buffer.byteLength(body), sha256: createHash("sha256").update(body).digest("hex") };
};
const old = staticOfflineWorkerV1([asset("/index.html")], "old");
const candidate = staticOfflineWorkerV1([...bodies.keys()].map(asset), "new");
const cacheName = worker => /^const CACHE = "([^"]+)"/u.exec(worker)[1];
const storeAsset = "await cache.put(asset.path, response);";
assert.equal(candidate.split(storeAsset).length, 2, "fixture expects one production cache write");
const reportCacheFailure = `try {
  ${storeAsset}
} catch (error) {
  const clients = await self.clients.matchAll({ type: "window", includeUncontrolled: true }).catch(() => []);
  for (const client of clients) client.postMessage({ type: "quota-probe-cache-error", name: error.name, path: asset.path });
  throw error;
}`;
const newWorker = candidate.replace(storeAsset, reportCacheFailure);
let worker = old;
let releaseBig;
const held = new Promise(resolve => { releaseBig = resolve; });
const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, "http://127.0.0.1");
  response.setHeader("cache-control", "no-store");
  if (pathname === "/offline-worker.js") {
    response.setHeader("content-type", "text/javascript; charset=utf-8");
    response.end(worker);
    return;
  }
  if (pathname === "/1-big") await held;
  const path = pathname === "/" ? "/index.html" : pathname;
  if (!bodies.has(path)) {
    response.writeHead(404).end();
    return;
  }
  response.setHeader("content-type", path === "/index.html" ? "text/html; charset=utf-8" : "text/plain");
  response.end(bodies.get(path));
});

server.listen(0, "127.0.0.1");
await once(server, "listening");
const origin = "http://127.0.0.1:" + server.address().port;
const oldCache = cacheName(old);
const nextCache = cacheName(candidate);
let browser;
let cdp;

try {
  browser = await chromium.launch({ headless: true });
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(origin);
  await page.evaluate(() => navigator.serviceWorker.register("/offline-worker.js").then(() => undefined));
  await page.waitForFunction(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    return registration?.active?.state === "activated";
  });
  await page.reload();
  const second = await context.newPage();
  await second.goto(origin);
  for (const client of [page, second]) {
    await client.waitForFunction(() => navigator.serviceWorker.controller !== null);
    await client.evaluate(() => { globalThis.oldController = navigator.serviceWorker.controller; });
  }

  await page.evaluate(() => new Promise((resolve, reject) => {
    const request = indexedDB.open("fixture-document", 1);
    request.onupgradeneeded = () => request.result.createObjectStore("documents");
    request.onerror = () => reject(request.error);
    request.onsuccess = () => {
      const db = request.result;
      const write = db.transaction("documents", "readwrite");
      write.objectStore("documents").put("kept", "note");
      write.oncomplete = () => { db.close(); resolve(); };
      write.onabort = () => { db.close(); reject(write.error); };
    };
  }));
  await page.evaluate(() => {
    globalThis.quotaRejections = [];
    navigator.serviceWorker.addEventListener("message", ({ data }) => {
      if (data?.type === "quota-probe-cache-error") globalThis.quotaRejections.push(data);
    });
  });
  cdp = await context.newCDPSession(page);
  const usage = await cdp.send("Storage.getUsageAndQuota", { origin });
  await cdp.send("Storage.overrideQuotaForOrigin", { origin, quotaSize: Math.ceil(usage.usage + 256 * 1024) });
  worker = newWorker;
  await page.evaluate(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    await registration.update();
  });
  await page.waitForFunction(async cacheName => Boolean(await caches.match("/0-small", { cacheName })), nextCache, { timeout: 15_000 });
  releaseBig();
  await page.waitForFunction(
    () => globalThis.quotaRejections.some(failure => failure.path === "/1-big"),
    undefined,
    { timeout: 30_000 },
  );
  const rejection = await page.evaluate(() => globalThis.quotaRejections.find(failure => failure.path === "/1-big"));
  assert.equal(rejection.name, "QuotaExceededError", "the failed worker cache write must report native quota enforcement");
  await page.waitForFunction(async key => {
    const registration = await navigator.serviceWorker.getRegistration();
    return !registration.installing && !(await caches.keys()).includes(key);
  }, nextCache);
  assert.ok((await page.evaluate(() => caches.keys())).includes(oldCache));
  for (const client of [page, second]) {
    assert.equal(await client.evaluate(() => navigator.serviceWorker.controller === globalThis.oldController), true);
  }

  await context.setOffline(true);
  try {
    await second.reload({ waitUntil: "domcontentloaded" });
    assert.equal(await second.title(), "quota probe");
  } finally {
    await context.setOffline(false);
  }
  const retained = await second.evaluate(() => new Promise((resolve, reject) => {
    const request = indexedDB.open("fixture-document");
    request.onerror = () => reject(request.error);
    request.onsuccess = () => {
      const db = request.result;
      const read = db.transaction("documents").objectStore("documents").get("note");
      read.onsuccess = () => { db.close(); resolve(read.result); };
      read.onerror = () => { db.close(); reject(read.error); };
    };
  }));
  assert.equal(retained, "kept");

  await cdp.send("Storage.overrideQuotaForOrigin", { origin });
  await page.evaluate(async () => {
    const registration = await navigator.serviceWorker.getRegistration();
    await registration.update();
  });
  await page.waitForFunction(async cacheName => {
    const registration = await navigator.serviceWorker.getRegistration();
    if (registration.waiting?.state !== "installed") return false;
    const matches = await Promise.all(["/index.html", "/0-small", "/1-big"].map(path => caches.match(path, { cacheName })));
    return matches.every(Boolean);
  }, nextCache, { timeout: 30_000 });
  console.log(JSON.stringify({ oldCache, nextCache, retained, nativeQuotaError: rejection.name, retryCachePresent: true }));
} finally {
  releaseBig();
  if (cdp) await cdp.send("Storage.overrideQuotaForOrigin", { origin }).catch(() => {});
  try {
    await browser?.close();
  } finally {
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
}
