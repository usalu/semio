import assert from "node:assert/strict";
import { resolve, sep } from "node:path";
import { chromium, expect } from "@playwright/test";

const root = resolve(process.argv[2]);
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  const filename = resolve(root, "." + (path === "/" ? "/index.html" : path));
  if (!filename.startsWith(root + sep)) return new Response(null, { status: 404 });
  const file = Bun.file(filename);
  return await file.exists() ? new Response(file) : new Response(null, { status: 404 });
} });
let browser;
try {
  browser = await chromium.launch({ headless: true, args: ["--disable-gpu"] });
  const page = await browser.newPage({ locale: "de-DE", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const paths = [], errors = [];
  page.on("request", (request) => paths.push(decodeURIComponent(new URL(request.url()).pathname)));
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("response", (response) => { if (!response.ok()) errors.push(`${response.status()} ${response.url()}`); });
  await page.addInitScript(() => {
    window.previewGpuRequests = 0;
    window.previewPersistRequests = 0;
    Object.defineProperty(navigator, "gpu", { configurable: true, value: { requestAdapter: async () => { window.previewGpuRequests++; return null; } } });
    Object.defineProperty(navigator.storage, "persist", { configurable: true, value: async () => { window.previewPersistRequests++; return true; } });
  });
  const unavailable = page.getByText("Dieser Editor ist in dieser Testversion nicht verfügbar.", { exact: true });
  assert.equal((await page.goto(server.url.href)).status(), 200);
  await expect(unavailable).toHaveCount(2);
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  await page.context().setOffline(true);
  const width = page.getByRole("slider", { name: "Breite", exact: true });
  await width.press("ArrowRight");
  await expect(width).toHaveValue("31");
  const rotation = page.getByRole("slider", { name: "Ansicht drehen", exact: true });
  await rotation.press("ArrowRight");
  await expect(rotation).toHaveValue("1");
  await page.evaluate(() => { location.hash = "/generation3d"; });
  await expect(unavailable).toHaveCount(1);
  const capabilities = await page.evaluate(() => ({ gpu: window.previewGpuRequests, persist: window.previewPersistRequests }));
  assert.deepEqual(capabilities, { gpu: 0, persist: 0 });
  assert(paths.every((path) => !path.endsWith("🔣️site.json") && !path.includes(".wasm") && !path.startsWith("/renderer-modules/") && !path.startsWith("/🔌️plugin-modules/")));
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ requests: paths.length, capabilities }));
} finally {
  await browser?.close();
  server.stop(true);
}
