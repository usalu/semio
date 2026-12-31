/** ⏸️ Checks cancellation of a pending Cache Storage request on the exact browser release. */
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { assertPausedBeforeParts, assertStartupRequestOrder, observeCadStartup, startupRequestPaths } from "./cad-startup-request-order.mjs";

const url = process.argv[2];
if (!url) throw Error("Provide the URL of the pinned CAD candidate");
const browser = await chromium.launch({
  channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined),
  headless: true,
  args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist"],
});
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1400, height: 900 } });
  const network = await observeCadStartup(page, url);
  await page.addInitScript(() => {
    const open = CacheStorage.prototype.open;
    CacheStorage.prototype.open = function(name) {
      if (name !== "semio-versioned-parts" || window.cadReleaseCacheOpen) return open.call(this, name);
      return new Promise(resolve => {
        window.cadReleaseCacheOpen = () => resolve(open.call(this, name));
      });
    };
  });
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 30000 });
  await page.waitForFunction(() => typeof window.cadReleaseCacheOpen === "function", undefined, { timeout: 15000 });
  await page.getByRole("button", { name: "Pause download", exact: true }).click({ timeout: 2000 });
  const resume = page.getByRole("button", { name: "Resume download", exact: true });
  await resume.waitFor({ timeout: 5000 });
  assertPausedBeforeParts(network.requests());
  assert.equal(await page.evaluate(() => window.cadStartupMeasurements.renderer), null, "Pause must precede renderer activation");
  await page.evaluate(() => window.cadReleaseCacheOpen());
  await resume.click();
  await page.waitForFunction(() => window.cadStartupMeasurements.scene !== null, undefined, { timeout: 120000 });
  const { manifest, boundaries } = await page.evaluate(async () => {
    const response = await fetch("/semio-site.json");
    if (!response.ok) throw Error("Candidate release manifest unavailable");
    const { timeOrigin, renderer, scene } = window.cadStartupMeasurements;
    return { manifest: await response.json(), boundaries: { timeOrigin, renderer, scene } };
  });
  assert.match(manifest.release, /^[0-9a-f]{12}$/u);
  if (process.env.CAD_EXPECTED_RELEASE) assert.equal(manifest.release, process.env.CAD_EXPECTED_RELEASE);
  const traffic = assertStartupRequestOrder(startupRequestPaths(manifest, page.url()), network.requests(), boundaries);
  console.log(JSON.stringify({
    release: manifest.release,
    pausedBeforeFirstPart: true,
    sceneMs: Math.round(boundaries.scene - boundaries.timeOrigin),
    ...traffic,
  }));
} finally {
  await browser.close();
}
