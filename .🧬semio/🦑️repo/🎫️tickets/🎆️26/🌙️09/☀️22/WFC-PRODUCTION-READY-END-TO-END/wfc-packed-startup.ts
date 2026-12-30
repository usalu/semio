/** ⏱️ Measures each actual packed WFC editor in an isolated cold context and its warm reload. */
import { packedLabelsV1 } from "./wfc-packed-label.ts";
import { packedReceiptDigestV1, servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { Page } from "playwright";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { isPackedBrowserV1 } from "./wfc-browser-options.ts";
import { SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
import cases from "./wfc-browser-cases.json" with { type: "json" };
import { startStartupMeasure, startupPhaseSucceeded } from "./wfc-startup-metrics.ts";

const [folder, name = "chromium", tag = "candidate"] = process.argv.slice(2);
assert.ok(folder, "Pass the existing packed publication directory");
assert.ok(isPackedBrowserV1(name), "Expected chromium, webkit or firefox");
assert.match(tag, /^[a-z0-9-]+$/u, "Use a simple report tag");
const root = resolve(folder), workspace = resolve(import.meta.dir, "../../../../../../..");
const manifestPath = join(root, SITE_MANIFEST);
const manifestBytes = await readFile(manifestPath);
const publicationManifestSha256 = packedReceiptDigestV1(manifestBytes);
const manifest = JSON.parse(manifestBytes.toString()) as { version: number; files: { path: string }[] };
assert.equal(manifest.version, 1);
const files = new Set(manifest.files.map(row => row.path));
assert.ok(site.editors.every(editor => files.has(editor.variant + "/index.html")), "All five packed editor pages are required");
const engines = await loadPlaywrightV1(workspace) as typeof import("playwright");
const engine = engines[name];
const browser = await engine.launch({ headless: true, ...(name === "chromium" && !existsSync(engine.executablePath()) ? { channel: "chrome" } : {}) });
const hosted = await servePackedSiteV1(root, publicationManifestSha256).catch(async error => { await browser.close(); throw error; });
const { origin } = hosted;
const reports: unknown[] = [];
let failed = false;
async function ready(page: Page, variant: string, label: string, locale: string) {
  await page.waitForFunction(() => document.querySelector("[data-shell-ready], [data-shell-error], [data-shell-not-found]"), null, { timeout: cases.timeoutMs });
  assert.equal(await page.locator("[data-shell-error], [data-shell-not-found]").count(), 0, "Editor error");
  assert.ok(await page.locator("[data-shell-ready]").count(), "Editor ready");
  assert.equal(await page.locator("#semio-site").evaluate(node => JSON.parse(node.textContent ?? "{}").current), variant);
  assert.equal(await page.locator("html").getAttribute("lang"), locale);
  assert.equal(await page.locator("[data-site-loading]").count(), 0);
  await page.waitForFunction(expected => (document.getElementById("playground.navbar.fixture")?.textContent ?? "").trim() === expected, label, { timeout: cases.timeoutMs });
}
try {
  const descriptor = JSON.parse((await hosted.readWfcDescriptor()).toString("utf8"));
  for (const locale of ["en", "de"] as const) for (const editor of site.editors) {
    assert.ok(editor.example);
    const label = packedLabelsV1(descriptor, editor.variant, editor.example).example[locale];
    const context = await browser.newContext({ locale, viewport: { width: 1280, height: 844 }, serviceWorkers: "allow" });
    await context.addInitScript(() => performance.setResourceTimingBufferSize(10000));
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => { if (errors.length < 20) errors.push(String(error).slice(0, 500)); });
    const url = new URL("/" + editor.variant + "/", origin); url.searchParams.set("example", editor.example);
    try {
      for (const phase of ["cold", "warm-reload"] as const) {
        const stop = startStartupMeasure(context, origin);
        const response = phase === "cold" ? await page.goto(url.href, { timeout: cases.timeoutMs, waitUntil: "commit" }) : await page.reload({ timeout: cases.timeoutMs, waitUntil: "commit" });
        assert.equal(response?.status(), 200, "Route response");
        await ready(page, editor.variant, label, locale);
        const measurement = await stop(page);
        const serviceWorkers = await page.evaluate(async () => ({ supported: "serviceWorker" in navigator, controlled: !!navigator.serviceWorker?.controller, registrations: "serviceWorker" in navigator ? (await navigator.serviceWorker.getRegistrations()).length : 0 }));
        reports.push({ variant: editor.variant, example: editor.example, locale, phase, measurement, serviceWorkers, pageErrors: [...errors] });
        console.log(JSON.stringify({ variant: editor.variant, locale, phase, readyMs: measurement.readyMs, completedResponseBodyBytes: measurement.completedResponseBodyBytes, pendingAtReady: measurement.pendingAtReady, pageErrors: errors.length }));
      }
    } catch (error) {
      failed = true; reports.push({ variant: editor.variant, locale, error: String(error).slice(0, 1000), pageErrors: [...errors] });
      console.error(JSON.stringify({ variant: editor.variant, locale, error: String(error).slice(0, 500) }));
    } finally {
      await context.close();
      if (!startupPhaseSucceeded(errors)) {
        failed = true; reports.push({ variant: editor.variant, locale, phase: "context-complete", pageErrors: [...errors] });
        console.error(JSON.stringify({ variant: editor.variant, locale, pageErrors: errors.length }));
      }
    }
  }
} finally {
  try { await browser.close(); } finally { await hosted.close(); }
  const output = join(import.meta.dir, "🗑️generated", "wfc-startup"); await mkdir(output, { recursive: true });
  await writeFile(join(output, name + "-" + tag + ".json"), JSON.stringify({ schema: "semio.wfc.startup/v1", browser: name, tag, browserVersion: browser.version(), publicationManifestSha256, host: "local GitHub Pages adapter", scope: "completed HTTP responses through ready; browser body sizes are not wire-byte totals; page timing excludes worker-only entries", reports }, null, 2));
}
if (failed) process.exitCode = 1;
