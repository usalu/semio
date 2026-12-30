import assert from "node:assert/strict";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = process.cwd(), generated = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated", pagePath = `${generated}/inspect-fixture.html`;
const fixture = JSON.parse(readFileSync("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🌐️browser/🧪️tests/🔣️matches.json", "utf8"));
const modulePath = "/" + encodeURI("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🌐️browser/🟦️.ts");
mkdirSync(resolve(generated), { recursive: true }); writeFileSync(resolve(pagePath), "<!doctype html><title>Cache inspection fixture</title>");
let server, browser;
try {
  server = await createServer({ configFile: false, root, logLevel: "silent", server: { host: "127.0.0.1", port: 0 } }); await server.listen();
  browser = await chromium.launch({ headless: true }); const page = await browser.newPage(); await page.goto(new URL(encodeURI(pagePath), server.resolvedUrls.local[0]).href);
  const observed = await page.evaluate(async ({ modulePath, fixture }) => {
    const { browserDownloadPorts } = await import(modulePath), base = location.origin + "/", name = "procedural-site:one", held = await caches.open(name), calls = [];
    await held.put(base + "common.js?old=1", new Response("abcd")); await held.put(base + "a.core.wasm", new Response("abc"));
    const wrapped = { open: async () => ({ match: (url, options) => { calls.push({ url, ignoreSearch: options?.ignoreSearch }); return held.match(url, options); } }) };
    try {
      const ports = browserDownloadPorts({ base, host: fixture.host, appChannel: fixture.appChannel, variants: ["a", "b"], fetch: async () => new Response(JSON.stringify(fixture.listing)), caches: wrapped, worker: async () => {} });
      const first = await ports.inspect(), firstCalls = calls.length;
      await held.put(base + "b.core.wasm", new Response("12345")); const second = await ports.inspect();
      return { first, second, firstCalls, calls };
    } finally { await caches.delete(name); }
  }, { modulePath, fixture });
  assert.deepEqual(observed.first, { a: { bytes: 7, ready: true }, b: { bytes: 9, ready: false } });
  assert.deepEqual(observed.second, { a: { bytes: 7, ready: true }, b: { bytes: 9, ready: true } });
  assert.equal(observed.firstCalls, 3); assert.equal(observed.calls.length, 6); assert.ok(observed.calls.every(call => call.ignoreSearch === true));
  console.log("Chromium Cache Storage inspection matches: 4 to", observed.firstCalls, "per inspection; second inspection rechecked all", observed.calls.length - observed.firstCalls);
} finally { await browser?.close(); await server?.close(); rmSync(resolve(pagePath), { force: true }); }
