import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import fixture from "./🔣️forest-mesh-delivery.json" with { type: "json" };
import { hideIndexedTriangles } from "./🧪️forest-mesh-control.mjs";

const { parseMeshDeliveryCatalog, meshAssetTransportUrl } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🖼️assets/🥽️mesh/🟦️.ts")).href);
const readJson = async path => JSON.parse(await readFile(path, "utf8"));
const owner = await readJson("🧰️framework/🔨️modules/🖼️assets/🥽️mesh/📇️catalog.json");
const collections = new Map(await Promise.all(owner.collections.map(async ({ catalog }) => [catalog, await readJson(catalog)])));
const catalog = parseMeshDeliveryCatalog(owner, path => collections.get(path));
assert.equal(meshAssetTransportUrl(fixture.identity, catalog), fixture.delivery);
const source = catalog.find(entry => entry.url === fixture.identity)?.source;
assert.ok(source);
const mesh = await readFile(source);
assert.equal(mesh.toString("ascii", 0, 4), "glTF");
assert.equal(mesh.readUInt32LE(8), mesh.length);

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    switch (decodeURIComponent(new URL(request.url).pathname)) {
      case "/":
        return new Response("<!DOCTYPE html><title>Mesh delivery</title>", { headers: { "content-type": "text/html" } });
      case "/worker.js":
        return new Response("onmessage = async ({ data }) => postMessage((await (await fetch(data)).arrayBuffer()).byteLength);", { headers: { "content-type": "text/javascript" } });
      case fixture.delivery:
        return new Response(mesh, { headers: { "content-type": "model/gltf-binary" } });
      default:
        return new Response("Not found", { status: 404 });
    }
  },
});
const browser = await chromium.launch({ channel: "chrome" });
try {
  const context = await browser.newContext();
  const page = await context.newPage();
  const origin = server.url.href;
  await page.goto(origin);
  const deliveryUrl = new URL(fixture.delivery, origin).href;
  const [delivery, byteLength] = await Promise.all([
    context.waitForEvent("response", { predicate: response => response.ok() && response.url() === deliveryUrl, timeout: 5000 }),
    page.evaluate(url => new Promise((resolve, reject) => {
      const worker = new Worker("/worker.js");
      worker.onmessage = event => { worker.terminate(); resolve(event.data); };
      worker.onerror = event => { worker.terminate(); reject(event.message); };
      worker.postMessage(url);
    }), deliveryUrl),
  ]);
  assert.equal(byteLength, mesh.length);
  assert.equal(delivery.headers()["content-type"], "model/gltf-binary");
  assert.equal((await page.request.get(new URL(fixture.identity, origin).href)).status(), 404);
  const controlledContext = await browser.newContext();
  const control = hideIndexedTriangles(mesh);
  let controlledRequests = 0;
  await controlledContext.route(deliveryUrl, async route => {
    controlledRequests++;
    await route.fulfill({ contentType: "model/gltf-binary", body: control });
  });
  const controlledPage = await controlledContext.newPage();
  await controlledPage.goto(origin);
  const controlledLength = await controlledPage.evaluate(url => new Promise((resolve, reject) => {
    const worker = new Worker("/worker.js");
    const timeout = setTimeout(() => { worker.terminate(); reject(new Error("Timed out")); }, 5000);
    worker.onmessage = event => { clearTimeout(timeout); worker.terminate(); resolve(event.data); };
    worker.onerror = event => { clearTimeout(timeout); worker.terminate(); reject(event.message); };
    worker.postMessage(url);
  }), deliveryUrl);
  assert.equal(controlledLength, mesh.length);
  assert.equal(controlledRequests, 1);
  console.log(`Observed ${byteLength} GLB bytes at the catalog transport and intercepted the controlled Chrome worker request`);
} finally {
  await browser.close();
  server.stop(true);
}
