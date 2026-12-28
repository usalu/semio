/** 🐌 Exercises the site worker during a stalled page navigation in a real browser. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { launchBrowser } from "./browser.mjs";

const fixture = JSON.parse(await readFile(new URL("./offline-slow-origin.json", import.meta.url), "utf8"));
const worker = (await readFile(new URL("../start/offline.js", import.meta.url), "utf8"))
  .replace("new Set([])", `new Set(${JSON.stringify([fixture.path])})`);
const html = (message) => `<!doctype html><meta charset="utf-8"><main>${message}</main><a href="${fixture.path}">Map</a>`;
let lateNavigation;
const server = createServer((request, response) => {
  const blockCache = { "cache-control": "no-store" };
  if (request.url === "/offline.js") {
    response.writeHead(200, { ...blockCache, "content-type": "text/javascript" });
    return response.end(worker);
  }
  response.setHeader("content-type", "text/html; charset=utf-8");
  if (lateNavigation && request.url === fixture.path) {
    lateNavigation.then(() => response.end(html(fixture.updated)));
    return;
  }
  response.end(html(request.url === fixture.path ? fixture.cached : "Control"));
});

await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
let browser, allowResponse;
try {
  browser = await launchBrowser();
  const page = await browser.context.newPage();
  const base = `http://127.0.0.1:${server.address().port}`;
  await page.goto(base);
  await page.evaluate(async () => {
    await navigator.serviceWorker.register("/offline.js");
    await navigator.serviceWorker.ready;
  });
  await page.waitForFunction(() => !!navigator.serviceWorker.controller);
  await page.evaluate(async (path) => { await (await fetch(path)).text(); }, fixture.path);
  await page.waitForFunction(async (path) => (await (await caches.open("semio-gis-offline")).match(path))?.ok, fixture.path);
  lateNavigation = new Promise((resolve) => { allowResponse = resolve; });

  const start = performance.now();
  await page.getByRole("link", { name: "Map" }).click({ timeout: 5000 });
  assert.equal(await page.locator("main").textContent({ timeout: 5000 }), fixture.cached);
  const elapsed = Math.round(performance.now() - start);
  assert.ok(elapsed >= fixture.softWaitMs - 200 && elapsed < fixture.softWaitMs + 2500, `navigation took ${elapsed} ms`);

  allowResponse();
  await page.waitForFunction(async ({ path, updated }) => {
    const saved = await (await caches.open("semio-gis-offline")).match(path);
    return (await saved?.text())?.includes(updated);
  }, fixture, { timeout: 5000 });
  console.log(`Chromium served the saved shell in ${elapsed} ms and refreshed it after the origin resumed`);
} finally {
  allowResponse?.();
  await browser?.close();
  await new Promise((resolve) => server.close(resolve));
}
