import assert from "node:assert/strict";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.equal(origin.hostname, "127.0.0.1");
const delivery = new URL(forest.delivery, origin).href;
const failMesh = process.env.SEMIO_REFUSE_WORLD_MESH === "1";
const cancelMesh = process.env.SEMIO_CANCEL_WORLD_MESH === "1";
assert.ok(!failMesh || !cancelMesh);
const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
try {
 for (const [variant, locale] of [["block3d", "en-US"], ["block5d", "de-DE"]] as const) {
  const context = await browser.newContext({ locale, viewport: { width: 1440, height: 900 } });
  const held = Promise.withResolvers<void>();
  const requestStarted = Promise.withResolvers<void>();
  let requested = 0;
  let released = false;
  await context.route(delivery, async route => {
   const attempt = ++requested;
   requestStarted.resolve();
   await held.promise;
   if (cancelMesh && attempt === 1) await route.abort().catch(() => undefined);
   else if (failMesh && attempt === 1) await route.fulfill({ status: 404, headers: { "cache-control": "no-store" }, body: "Mesh missing" });
   else await route.continue();
  });
  const page = await context.newPage();
  const faults: string[] = [];
  page.on("pageerror", error => { faults.push(error.message); if (process.env.SEMIO_MESH_ERROR_TRACE === "1") console.error(error.stack); });
  try {
   const url = new URL("/" + variant + "/", origin);
   url.searchParams.set("example", forest.example);
   assert.ok((await page.goto(url.href, { waitUntil: "domcontentloaded" }))?.ok());
   const world = page.locator(`[data-surface-id="window:${variant}-world"]:visible`).first();
   const canvas = world.locator("canvas").first();
   await canvas.waitFor({ timeout: 45_000 });
   let timeout: ReturnType<typeof setTimeout>;
   try {
    await Promise.race([requestStarted.promise, new Promise<never>((_, reject) => {
     timeout = setTimeout(() => reject(new Error("The authored forest asset was never requested")), 30_000);
    })]);
   } finally { clearTimeout(timeout!); }
   assert.ok(requested > 0);
   assert.equal(await page.evaluate(asset => performance.getEntriesByName(asset, "resource").length, delivery), 0);
   const loading = world.locator('[data-slot="world-mesh-loading"]');
   const label = locale === "de-DE" ? "Netze werden geladen" : "Loading meshes";
   const requireLoading = process.env.SEMIO_EXPECT_WORLD_MESH_LOADING === "1";
   if (requireLoading) {
    await loading.getByRole("progressbar", { name: label }).waitFor({ timeout: 8000 });
    assert.equal(await loading.getAttribute("data-pending-meshes"), "1");
   }
   const startupState = await world.locator("[role=status]").evaluateAll(nodes => nodes.map(node => ({
    busy: node.getAttribute("aria-busy"), text: node.textContent?.trim() ?? "",
   })));
   const rect = await canvas.boundingBox();
   assert.ok(rect && rect.width > 40 && rect.height > 40);
   const zoomWorld = async () => {
    const before = await world.getAttribute("data-viewport-camera-json");
    assert.ok(before);
    await page.mouse.move(rect.x + rect.width * 0.5, rect.y + rect.height * 0.55);
    await page.mouse.wheel(0, -180);
    await page.waitForFunction(({ variant, before }) => {
     const next = document.querySelector(`[data-surface-id="window:${variant}-world"]`)?.getAttribute("data-viewport-camera-json");
     return Boolean(next && next !== before);
    }, { variant, before }, { timeout: 8_000 });
   };
   await zoomWorld();
   assert.equal(released, false);
   assert.equal(await page.evaluate(asset => performance.getEntriesByName(asset, "resource").length, delivery), 0);
   if (cancelMesh) {
    const stoppedRequest = page.waitForEvent("requestfailed", {
     predicate: request => request.url() === delivery, timeout: 15_000,
    });
    await loading.getByRole("button", { name: locale === "de-DE" ? "Laden der Netze abbrechen" : "Cancel mesh loading" }).click();
    assert.match((await stoppedRequest).failure()?.errorText ?? "", /ERR_ABORTED/);
    const cancelled = world.locator('[data-slot="world-mesh-cancelled"][data-cancelled-meshes="1"]');
    await cancelled.getByText(locale === "de-DE" ? "Laden der Netze gestoppt" : "Mesh loading stopped").waitFor();
    assert.equal(await loading.getAttribute("data-pending-meshes"), "0");
    assert.equal(await world.locator('[data-slot="world-mesh-failed"]').getAttribute("data-failed-meshes"), "0");
    await zoomWorld();
    released = true;
    held.resolve();
    const recovery = page.waitForResponse(item => item.url() === delivery && item.ok(), { timeout: 30_000 });
    await cancelled.getByRole("button", { name: locale === "de-DE" ? "Laden der Netze fortsetzen" : "Resume mesh loading" }).click();
    await recovery;
    await cancelled.waitFor({ state: "hidden", timeout: 15_000 });
    await loading.getByRole("progressbar", { name: label }).waitFor({ state: "hidden", timeout: 15_000 });
    await page.waitForFunction(asset => (performance.getEntriesByName(asset, "resource") as PerformanceResourceTiming[])
     .some(entry => entry.responseEnd > 0 && entry.decodedBodySize > 80_000), delivery, { timeout: 15_000 });
    assert.equal(requested, 2);
    assert.deepEqual(faults, []);
    console.log(JSON.stringify({ variant, locale, cancelledHttpRequest: true, resumedSameUrl: true }));
    continue;
   }
   const response = page.waitForResponse(item =>
    item.url() === delivery && (failMesh ? item.status() === 404 : item.ok()), { timeout: 30_000 });
   released = true;
   held.resolve();
   await response;
   if (failMesh) {
    const fault = world.locator('[data-slot="world-mesh-failed"][data-failed-meshes="1"]');
    await fault.getByText(locale === "de-DE" ? "Netze konnten nicht geladen werden" : "Mesh loading failed").waitFor({ timeout: 15_000 });
    await loading.getByRole("progressbar", { name: label }).waitFor({ state: "hidden", timeout: 15_000 });
    assert.equal(await loading.getAttribute("data-pending-meshes"), "0");
    assert.equal(await canvas.isVisible(), true);
    await zoomWorld();
    const retry = fault.getByRole("button", { name: locale === "de-DE" ? "Netze erneut laden" : "Retry mesh loading" });
    const recovery = page.waitForResponse(item => item.url() === delivery && item.ok(), { timeout: 30_000 });
    await retry.click();
    await recovery;
    await fault.waitFor({ state: "hidden", timeout: 15_000 });
    await loading.getByRole("progressbar", { name: label }).waitFor({ state: "hidden", timeout: 15_000 });
    await page.waitForFunction(asset => (performance.getEntriesByName(asset, "resource") as PerformanceResourceTiming[])
     .some(entry => entry.responseEnd > 0 && entry.decodedBodySize > 80_000), delivery, { timeout: 15_000 });
    assert.equal(requested, 2, "All consumers should share the same source retry");
    assert.deepEqual(faults, []);
    console.log(JSON.stringify({ variant, locale, refusedUrl: true, cameraInteractiveAfterFailure: true, retriedSameUrl: true }));
    continue;
   }
   const loaded = await page.waitForFunction(asset => (performance.getEntriesByName(asset, "resource") as PerformanceResourceTiming[])
    .find(entry => entry.responseEnd > 0)?.decodedBodySize, delivery, { timeout: 30_000 });
   const loadedBytes = await loaded.jsonValue();
   assert.ok(typeof loadedBytes === "number" && loadedBytes > 0);
   if (requireLoading) {
    await loading.getByRole("progressbar", { name: label }).waitFor({ state: "hidden", timeout: 15_000 });
    assert.equal(await loading.getAttribute("data-pending-meshes"), "0");
   }
   assert.equal(await canvas.isVisible(), true);
   assert.deepEqual(faults, []);
   console.log(JSON.stringify({ variant, locale, cameraInteractiveWhilePending: true, requests: requested, loadedBytes, startupState }));
  } finally {
   held.resolve();
   await context.close();
  }
 }
} finally {
 await browser.close();
}
