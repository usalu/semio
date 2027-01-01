import { chromium } from "playwright";
import { deepStrictEqual, ok } from "node:assert";
const script = Bun.file(new URL("./🗑️generated/block5d-catalog-chrome.js", import.meta.url));
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  if (new URL(request.url).pathname === "/fixture.js") return new Response(script, { headers: { "content-type": "text/javascript" } });
  return new Response('<script type="module" src="/fixture.js"></script>', { headers: { "content-type": "text/html" } });
} });
let browser;
try {
  browser = await chromium.launch({ channel: "chrome", headless: true });
  const page = await browser.newPage();
  const errors: string[] = [];
  page.on("console", message => console.log("browser:", message.text()));
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(server.url.href);
  await page.waitForFunction(() => "verifyCatalogChrome" in globalThis, undefined, { timeout: 5000 });
  const result = await Promise.race([page.evaluate(() => (globalThis as typeof globalThis & { verifyCatalogChrome(): Promise<{ pages: number; planPages: number; planBytes: number; storedBytes: number; inlineBytes: number; staleAbort: boolean; staged: number; worldGeometry: boolean; corruptRefused: boolean; holders: number }> }).verifyCatalogChrome()), new Promise<never>((_, reject) => setTimeout(() => reject(Error("browser verification timeout")), 30000).unref())]);
  ok(result.pages >= 4); ok(result.planPages > 128); ok(result.planBytes > 256 * 1024); ok(result.storedBytes > 3 * 1024 * 1024); ok(result.inlineBytes > 196608);
  deepStrictEqual({ staleAbort: result.staleAbort, staged: result.staged, worldGeometry: result.worldGeometry, corruptRefused: result.corruptRefused, holders: result.holders }, { staleAbort: true, staged: 2, worldGeometry: true, corruptRefused: true, holders: 0 });
  deepStrictEqual(errors, []);
  console.log(JSON.stringify({ ...result, indexedDB: "Chrome", authority: "mock", pageErrors: errors.length }));
} finally { await browser?.close(); server.stop(true); }
