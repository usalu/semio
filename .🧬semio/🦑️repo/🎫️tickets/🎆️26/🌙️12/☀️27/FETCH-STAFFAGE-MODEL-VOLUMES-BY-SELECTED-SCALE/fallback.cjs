/** 🚑️ A failed scoped head falls back to the full asset without replacing the document. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18828";
  const [headPath, fullPath] = process.argv.slice(3);
  const matches = (url, path, token) => path ? new URL(url).pathname === new URL(path, origin).pathname : decodeURIComponent(url).includes(token) && decodeURIComponent(url).includes("walking-commuter");
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US" });
      let heads = 0, full = 0, replacements = 0;
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      page.on("framenavigated", (frame) => { if (frame === page.mainFrame() && frame.url().includes("__staffage_recovery-")) replacements++; });
      await page.route("**/*", (route) => {
        const url = route.request().url();
        if (matches(url, headPath, "staffage-head:")) { heads++; return route.abort("failed"); }
        if (matches(url, fullPath, "staffage-asset:")) full++;
        return route.continue();
      });
      await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
      await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
      assert.equal(heads, 1);
      assert.equal(full, 1);
      assert.equal(replacements, 0);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine, heads, full, replacements }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
