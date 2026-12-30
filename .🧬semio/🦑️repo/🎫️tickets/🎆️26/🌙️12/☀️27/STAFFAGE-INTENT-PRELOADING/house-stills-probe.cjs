/** 🏠️ Checks served house artwork and the deliberate missing-image fallback. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const engine = process.argv[3] === "webkit" ? webkit : chromium;
  const browser = await engine.launch({ headless: true, ...(engine === chromium && { channel: "chrome" }) });
  try {
    const slug = "courtyard-pool-house";
    const path = `/staffage-stills/houses/${slug}/`;
    const base = process.argv[2];
    for (const fallback of [false, true]) {
      const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US" });
      const errors = [];
      const files = [];
      page.on("pageerror", (error) => errors.push(error.message));
      page.on("response", (response) => { if (response.url().includes(path)) files.push(response.status()); });
      if (fallback) await page.route(`**${path}*`, (route) => route.fulfill({ status: 404, body: "Unavailable in this probe" }));
      await page.goto(new URL("#/houses", base).href);
      if (fallback) {
        const rendered = page.locator(`[data-preview="${slug}"] [data-viewpoint="axonometric"] svg`).first();
        await rendered.waitFor({ timeout: 60000 });
      } else {
        const rendered = page.locator(`[data-preview="${slug}"][data-still="axonometric"] img`).last();
        await rendered.waitFor({ timeout: 60000 });
        assert(await rendered.evaluate((image) => image.complete && image.naturalWidth > 0));
      }
      assert.equal(files.length, 2);
      assert(files.every((status) => status === (fallback ? 404 : 200)));
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ fallback, elevationStatus: files[0], axonometricStatus: files[1], rendered: true }));
      await page.close();
    }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
