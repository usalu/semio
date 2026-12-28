import assert from "node:assert/strict";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.equal(origin.hostname, "127.0.0.1");
const variant = process.env.SEMIO_STARTUP_ROUTE ?? "block3d";
assert.ok(variant === "block3d" || variant === "block5d");
const locale = variant === "block3d" ? "en-US" : "de-DE";
const label = locale === "de-DE" ? "Netze werden geladen" : "Loading meshes";
const prefix = Number(process.env.SEMIO_MESH_PROGRESS_BYTES);
const release = process.env.SEMIO_MESH_PROGRESS_RELEASE;
assert.ok(Number.isInteger(prefix) && prefix > 0 && release?.startsWith("/"));
const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
try {
 const context = await browser.newContext({ locale, viewport: { width: 1440, height: 900 } });
 const page = await context.newPage();
 const errors: string[] = [];
 page.on("pageerror", error => errors.push(error.message));
 const delivery = new URL(forest.delivery, origin).href;
 const response = page.waitForResponse(item => item.url() === delivery && item.ok(), { timeout: 45_000 });
 const url = new URL("/" + variant + "/", origin);
 url.searchParams.set("example", forest.example);
 try {
  const [request, actual] = await Promise.all([
   page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 45_000 }),
   response,
  ]);
  assert.ok(request?.ok());
  const total = Number((await actual.allHeaders())["content-length"]);
  assert.ok(Number.isSafeInteger(total) && total > prefix);
  const world = page.locator(`[data-surface-id="window:${variant}-world"]:visible`).first();
  const canvas = world.locator("canvas").first();
  await canvas.waitFor({ timeout: 45_000 });
  const progress = world.getByRole("progressbar", { name: label });
  await progress.waitFor({ timeout: 12_000 });
  await page.waitForFunction(({ variant, total, prefix }) => {
   const node = document.querySelector<HTMLProgressElement>(`[data-surface-id="window:${variant}-world"] [data-slot="world-mesh-loading"] progress`);
   return node?.value === prefix && node.max === total;
  }, { variant, total, prefix }, { timeout: 10_000 });
  assert.equal(await progress.getAttribute("value"), String(prefix));
  assert.equal(await progress.getAttribute("max"), String(total));
  assert.equal(await page.evaluate(asset => performance.getEntriesByName(asset, "resource").length, delivery), 0);
  assert.equal((await page.request.post(new URL(release, origin).href)).status(), 204);
  await page.waitForFunction(asset => (performance.getEntriesByName(asset, "resource") as PerformanceResourceTiming[])
   .some(entry => entry.responseEnd > 0), delivery, { timeout: 20_000 });
  await progress.waitFor({ state: "hidden", timeout: 15_000 });
  assert.equal(await world.locator('[data-slot="world-mesh-failed"]').getAttribute("data-failed-meshes"), "0");
  assert.equal(await canvas.isVisible(), true);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ variant, locale, observedBytes: prefix, totalBytes: total, complete: true }));
 } finally {
  await page.request.post(new URL(release, origin).href).catch(() => undefined);
  await context.close();
 }
} finally {
 await browser.close();
}
