/** 🧭️ Checks the installed upgrade baseline through its real published entry and editor boot. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { navigatePagesReleaseV1, preflightPagesPinV1 } from "./pages-smoke-pin-dec30.mjs";

const [origin, version, manifestSha256] = process.argv.slice(2);
const pin = await preflightPagesPinV1(origin, version, fetch, { manifestSha256, previewUpgradeBaseline: true });
const fixture = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json", import.meta.url), "utf8"));
const browser = await chromium.launch({ channel: "chrome", timeout: 10000, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const page = await browser.newPage({ locale: "en", viewport: { width: 1440, height: 900 } });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const phase of ["cold", "reload"]) {
    const { navigation, manifest } = await navigatePagesReleaseV1(page, origin, pin, phase);
    assert.equal(navigation.status(), 200);
    assert.equal(manifest.kind, "preview");
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 30000 });
    const output = await page.evaluate(() => ({
      ready: document.documentElement.dataset.semioOsReady,
      error: document.documentElement.dataset.semioOsError,
      locale: document.documentElement.lang,
      title: document.title,
    }));
    assert.equal(output.error, undefined, JSON.stringify(output));
    assert.equal(output.ready, fixture.ready, JSON.stringify(output));
    const canvas = page.locator('[data-surface-role="editor"] canvas:visible').first();
    await canvas.waitFor({ timeout: 15000 });
    const { width, height } = await canvas.boundingBox();
    assert(width > 0 && height > 0);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ phase, ...output, width, height, version: manifest.version }));
  }
} finally {
  await browser.close();
}
