/** ⏸️ Checks cancellation of a pending Cache Storage request on the exact browser release. */
import assert from "node:assert/strict";
import { chromium } from "playwright";

const url = process.argv[2];
if (!url) throw Error("Provide the URL of the pinned CAD candidate");
const origin = new URL(url).origin;
const browser = await chromium.launch({
  channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined),
  headless: true,
  args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist"],
});
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1400, height: 900 } });
  const startupNetwork = [];
  page.on("request", request => {
    const target = new URL(request.url());
    if (target.origin === origin && target.pathname.includes("/semio-parts/")) startupNetwork.push(target.pathname);
  });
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
  assert.deepEqual(startupNetwork, [], "The first attempt must pause before any core request");
  await page.evaluate(() => window.cadReleaseCacheOpen());
  await resume.click();
  await page.locator("#cad-play-shape [data-instances-json]:visible").first().waitFor({ timeout: 120000 });
  const manifest = await page.evaluate(async () => (await fetch("/semio-site.json")).json());
  assert.match(manifest.release, /^[0-9a-f]{12}$/u);
  if (process.env.CAD_EXPECTED_RELEASE) assert.equal(manifest.release, process.env.CAD_EXPECTED_RELEASE);
  const expected = [...new Set(manifest.files.filter(file => file.load !== "on-demand").flatMap(file => file.parts.map(part => part.path)))].sort();
  assert.ok(expected.length > 0);
  assert.deepEqual(startupNetwork.toSorted(), expected, "Resume requests each required core part exactly once");
  console.log(`CAD ${manifest.release} paused while opening Cache Storage and resumed all ${expected.length} required parts`);
} finally {
  await browser.close();
}
