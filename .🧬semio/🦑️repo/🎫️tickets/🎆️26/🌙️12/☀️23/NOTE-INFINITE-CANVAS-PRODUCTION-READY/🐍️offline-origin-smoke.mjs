/** 🌐️ Exercises the release service-worker generator against an actual browser and controlled localhost origin. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { chromium, firefox, webkit } from "playwright";

const engineName = process.argv[2] ?? "chromium";
const engines = { chromium, firefox, webkit };
if (!Object.hasOwn(engines, engineName)) throw new Error("Unknown browser engine: " + engineName);

const { staticOfflineRegistrationV1, staticOfflineWorkerV1 } = await import(pathToFileURL(resolve(
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🌐️static-offline/🟦️.mjs",
)).href);
const title = "Note offline origin probe";
const index = "<!doctype html><meta charset=utf-8><title>" + title + "</title><main data-ready>Current release</main>" +
  "<script type=module src=/offline-register.js></script>";
const present = "export const probe = true;";
const registration = staticOfflineRegistrationV1("/offline-worker.js", "[data-ready]");
const asset = (path, text) => ({ path, bytes: Buffer.byteLength(text), sha256: createHash("sha256").update(text).digest("hex") });
const inventory = (script) => [asset("/index.html", index), asset("/asset.js", script), asset("/offline-register.js", registration)];
const workers = [
  staticOfflineWorkerV1(inventory(present), "same-release-label"),
  staticOfflineWorkerV1(inventory("export const probe = false;"), "same-release-label"),
];
const key = (version) => /^const CACHE = "([^"]+)";/u.exec(workers[version])[1];
const counters = [0, 0];
let version = 0;
let unavailable = false;
let dropped = false;
let finishBadRequests;
const badRequests = new Promise(resolve => { finishBadRequests = resolve; });
const server = createServer((request, response) => {
  const path = new URL(request.url, "http://127.0.0.1").pathname;
  const send = (status, type, body) => response.writeHead(status, { "content-type": type, "cache-control": "no-store" }).end(body);
  if (path === "/asset.js" && ++counters[version] === 2 && version === 1) finishBadRequests();
  if (request.url === "/asset.js?stall=1") return;
  if (path === "/offline-worker.js") return send(200, "text/javascript", workers[version]);
  if (unavailable) return send(503, "text/plain", "temporarily unavailable");
  if (path === "/asset.js" && !dropped) {
    dropped = true;
    response.writeHead(200, { "content-type": "text/javascript", "content-length": 400 });
    response.write("export const");
    setImmediate(() => response.destroy());
    return;
  }
  if (path === "/" || path === "/index.html") return send(200, "text/html", index);
  if (path === "/offline-register.js") return send(200, "text/javascript", registration);
  if (path === "/asset.js") return send(200, "text/javascript", present);
  if (path === "/favicon.ico") return send(204, "image/x-icon", "");
  return send(404, "text/plain", "not found");
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const url = "http://127.0.0.1:" + server.address().port + "/";
let browser;
let firefoxProfile;
try {
  if (engineName === "firefox" && process.platform === "darwin") {
    const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
    firefoxProfile = await mkdtemp(join(generated, "offline-origin-firefox-"));
  }
  browser = await engines[engineName].launch(firefoxProfile ? { env: { ...process.env, CFFIXED_USER_HOME: firefoxProfile } } : {});
  const context = await browser.newContext();
  const page = await context.newPage();
  const faults = [];
  context.on("page", child => child.on("pageerror", error => faults.push(error.message)));
  page.on("pageerror", error => faults.push(error.message));
  await page.goto(url);
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null);
  assert.ok(dropped && counters[0] >= 2, "the install recovered after an interrupted response");
  assert.deepEqual(await page.evaluate(() => caches.keys()), [key(0)]);

  const pinned = await page.evaluate(async () => {
    const response = await fetch("/asset.js");
    let rejected = false;
    try { await fetch("/asset.js?stall=1"); } catch { rejected = true; }
    return { status: response.status, text: await response.text(), rejected };
  });
  assert.deepEqual(pinned, { status: 200, text: present, rejected: true });

  version = 1;
  await page.evaluate(async () => { const registration = await navigator.serviceWorker.ready; await registration.update(); });
  const timeout = AbortSignal.timeout(10000);
  await Promise.race([badRequests, once(timeout, "abort").then(() => { throw new Error("updated asset was not requested twice"); })]);
  await page.waitForFunction(async (candidate) => {
    const registration = await navigator.serviceWorker.ready;
    return !registration.installing && !(await caches.keys()).includes(candidate);
  }, key(1));
  assert.ok(counters[1] >= 2, "the updated worker attempted to validate the invalid asset");
  assert.deepEqual(await page.evaluate(() => caches.keys()), [key(0)]);

  unavailable = true;
  assert.equal((await page.reload()).status(), 200);
  assert.equal(await page.title(), title);
  await context.setOffline(true);
  const reopened = await context.newPage();
  assert.equal((await reopened.goto(url)).status(), 200);
  assert.equal(await reopened.title(), title);
  assert.deepEqual(faults, []);
  console.log(engineName + " verified interrupted installation, failed-update isolation, pinned static assets, navigation fallback and offline reopen.");
} finally {
  await browser?.close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  if (firefoxProfile) {
    execFileSync("/bin/chmod", ["-R", "-P", "-N", firefoxProfile]);
    await rm(firefoxProfile, { recursive: true, force: true });
  }
}
