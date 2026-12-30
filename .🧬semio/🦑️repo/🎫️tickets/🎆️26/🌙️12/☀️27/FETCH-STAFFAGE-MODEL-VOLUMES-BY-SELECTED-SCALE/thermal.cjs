/** 🌡️ A thermal model hydrates worker inputs before live airflow starts. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
const partScale = (url) => { const path = decodeURIComponent(new URL(url).pathname); const match = path.match(/staffage-volume-(50|100|200|500)-/u) ?? path.match(/@staffage-volume\/[0-9a-f]+\/(50|100|200|500)$/u); return match ? Number(match[1]) : null; };
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18794";
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US" });
      const volumes = [], errors = [];
      page.on("request", (request) => { const scale = partScale(request.url()); if (scale !== null) volumes.push(scale); });
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto(`${origin}/#/humans/walking-commuter?vp=model&view=thermal`, { waitUntil: "domcontentloaded" });
      await page.locator('[data-model-stage][data-asset="walking-commuter"][data-view="thermal"][data-state="ready"]:visible').first().waitFor({ timeout: 120000 });
      await page.waitForTimeout(1000);
      assert.deepEqual(volumes.sort((a, b) => a - b), [50, 100, 200, 500]);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine, state: "thermal ready", volumes }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
