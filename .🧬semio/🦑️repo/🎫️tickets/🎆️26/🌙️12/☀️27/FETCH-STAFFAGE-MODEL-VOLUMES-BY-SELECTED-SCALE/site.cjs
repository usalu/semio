/** 📐️ A direct model fetches only its selected volume before its first frame. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
const partScale = (url) => { const path = decodeURIComponent(new URL(url).pathname); const match = path.match(/staffage-volume-(50|100|200|500)-/u) ?? path.match(/@staffage-volume\/[0-9a-f]+\/(50|100|200|500)$/u); return match ? Number(match[1]) : null; };
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18828";
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US" });
      const volumes = [], errors = [];
      page.on("request", (request) => { if (partScale(request.url()) !== null) volumes.push(request.url()); });
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
      try {
        await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
        assert.equal(volumes.length, 1);
        assert(partScale(volumes[0]) === 100);
        await page.evaluate(() => { location.hash = "#/humans/walking-commuter?vp=model&scale=50"; });
        await page.locator('[data-model-stage][data-asset="walking-commuter"][data-scale="50"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
        assert.equal(volumes.filter((url) => partScale(url) === 50).length, 1);
        await page.evaluate(() => { location.hash = "#/humans/walking-commuter?vp=model&scale=100"; });
        await page.locator('[data-model-stage][data-asset="walking-commuter"][data-scale="100"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
        assert.equal(volumes.filter((url) => partScale(url) === 100).length, 1);
        await page.evaluate(() => { location.hash = "#/humans/walking-commuter?vp=plan&scale=50"; });
        await page.locator('[data-staffage-figure][data-asset="walking-commuter"][data-viewpoint="plan"]:visible').first().waitFor({ timeout: 90000 });
        assert.deepEqual(volumes.map((url) => partScale(url)).sort((a, b) => a - b), [50, 100, 200, 500]);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, state: "ready", volumes }));
      } catch (error) {
        console.error(JSON.stringify({ engine, volumes, errors, text: (await page.locator("body").innerText()).slice(0, 1000) }));
        throw error;
      }
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
