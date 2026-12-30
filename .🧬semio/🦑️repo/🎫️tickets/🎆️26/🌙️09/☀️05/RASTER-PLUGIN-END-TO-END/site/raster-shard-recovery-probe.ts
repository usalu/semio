import assert from "node:assert/strict";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { PACKED_LOAD_SCOPE_PREFIX } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";
import { emptyExample, exportPixels, waitForImport } from "./raster-release-browser.ts";
import { verifyReloadKeepsSaving } from "./raster-followup-gate.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";

const folder = process.argv[2];
assert.ok(folder, "A packed Raster folder is required");
const timeout = 180_000;
const { server, origin } = await serveStaticSite(resolve(folder));
const diagnostics = new AbortController();
const abort = () => diagnostics.abort();

try {
  const browser = await chromium.launch({ headless: true });
  const close = () => { void browser.close().catch(() => undefined); };
  diagnostics.signal.addEventListener("abort", close, { once: true });
  process.once("SIGINT", abort);
  process.once("SIGTERM", abort);
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
    await context.route("**/*", route => new URL(route.request().url()).origin === origin ? route.continue() : route.abort());
    await context.addInitScript(() => Object.defineProperty(navigator, "hardwareConcurrency", { value: 2 }));
    await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
    const page = await context.newPage();
    assert.ok((await page.goto(origin, { waitUntil: "commit", timeout }))?.ok());
    await page.locator("[data-semio-os-ready]").waitFor({ timeout });
    await dismissIntroduction(page);
    await verifyReloadKeepsSaving(page, { emptyExample, exportPixels, waitForImport });
    const before = await exportPixels(page);
    assert.ok(before.data.length > 0);
    const workers = await Promise.all(page.workers().map(async worker => ({ worker, name: await worker.evaluate(() => self.name).catch(() => "") })));
    const owned = workers.filter(({ name }) => name.startsWith(PACKED_LOAD_SCOPE_PREFIX));
    assert.equal(owned.length, 1, "The constrained profile must have one live packed shard");
    const worker = owned[0]!.worker;
    const fault = "Raster packed single-shard recovery witness";
    const consoleReceipt = page.waitForEvent("console", {
      timeout,
      predicate: message => /raster#\d+.*died with shard 0/u.test(message.text()),
    });
    const replacement = page.waitForEvent("worker", { timeout, predicate: next => next.url() === worker.url() });
    const recovery = page.getByText(/^The editor was restarted\./u).waitFor({ timeout });
    const [receipt, successor] = await Promise.all([
      consoleReceipt, replacement, recovery,
      worker.evaluate(message => { setTimeout(() => { throw new Error(message); }, 0); }, fault),
    ]);
    assert.notEqual(worker, successor);
    await waitForDocumentOpening(page, timeout);
    const after = await exportPixels(page);
    assert.deepEqual([after.info.width, after.info.height, after.info.channels], [before.info.width, before.info.height, before.info.channels]);
    assert.ok(after.data.equals(before.data), "The recovered editor must retain exact stored pixels");
    console.log("Raster restored exact stored pixels after an uncaught error on the sole packed shard", receipt.text());
  } finally {
    process.removeListener("SIGINT", abort);
    process.removeListener("SIGTERM", abort);
    diagnostics.signal.removeEventListener("abort", close);
    await browser.close().catch(() => undefined);
  }
} finally {
  server.closeAllConnections();
  server.close();
}
