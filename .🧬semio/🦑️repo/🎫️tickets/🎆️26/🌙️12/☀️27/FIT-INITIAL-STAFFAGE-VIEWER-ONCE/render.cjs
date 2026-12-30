/** 🖼️ Independently compares exact-package model pixels across initial camera presets. */
const assert = require("node:assert/strict");
const { PNG } = require("pngjs");
const { chromium, webkit } = require("playwright");
const [reference, candidate] = process.argv.slice(2);
assert(reference && candidate, "Pass reference and candidate origins");

async function image(browser, origin, preset, viewport) {
  const page = await browser.newPage({ viewport, locale: "en-US", reducedMotion: "reduce" });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  try {
    await page.goto(`${origin}/#/humans/walking-commuter?vp=model&pose=standing&view=light-solid&cam=${preset}`, { waitUntil: "commit" });
    const stage = page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first();
    await stage.waitFor({ timeout: 90000 });
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    const canvas = stage.locator("canvas").first();
    await canvas.scrollIntoViewIfNeeded();
    const pixels = PNG.sync.read(await canvas.screenshot());
    assert.deepEqual(errors, []);
    return pixels;
  } finally { await page.context().close(); }
}

(async () => {
  for (const [engine, driver, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await driver.launch({ headless: true, ...options });
    try {
      const cases = [["front", { width: 1000, height: 800 }], ["perspective", { width: 1000, height: 800 }], ["perspective", { width: 390, height: 844 }]];
      for (const [preset, viewport] of process.env.STAFFAGE_RENDER_PHONE_ONLY ? cases.slice(-1) : cases) {
        const before = await image(browser, reference, preset, viewport), after = await image(browser, candidate, preset, viewport);
        assert.equal(before.width, after.width); assert.equal(before.height, after.height);
        let changed = 0, magnitude = 0, ink = 0;
        const colors = new Set();
        for (let i = 0; i < before.data.length; i += 4) {
          const delta = Math.max(...[0, 1, 2].map((k) => Math.abs(before.data[i + k] - after.data[i + k])));
          if (delta > 2) changed++;
          magnitude += delta;
          if (Math.min(before.data[i], before.data[i + 1], before.data[i + 2]) < 235) ink++;
          colors.add((before.data[i] << 16) | (before.data[i + 1] << 8) | before.data[i + 2]);
        }
        const fraction = changed / (before.width * before.height);
        console.log(JSON.stringify({ engine, preset, width: before.width, height: before.height, ink, colors: colors.size, changed, fraction, meanMaximumDelta: magnitude / (before.width * before.height) }));
        assert.ok(ink > 100, "Reference model has no visible pixels");
        assert.ok(colors.size > 2, "Reference model has no visible color variation");
        assert.ok(fraction < 0.005, "Initial model pixels differ");
      }
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
