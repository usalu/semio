/** 📚️ Verify that a direct row survives the later catalog manifest. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
const isManifest = (url) => process.argv[3] ? new URL(url).pathname === new URL(process.argv[3], process.argv[2]).pathname : decodeURIComponent(url).includes("staffage-document:") && decodeURIComponent(url).includes("/🗂️catalog/🔣️.json.mjs");
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18825";
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US" });
      const requests = [], errors = [];
      let release;
      const held = new Promise((resolve) => { release = resolve; });
      page.on("request", (request) => requests.push(decodeURIComponent(request.url())));
      page.on("pageerror", (error) => errors.push(error.message));
      await page.route("**/*", async (route) => { if (isManifest(route.request().url())) await held; await route.continue(); });
      await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
      await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
      assert.equal(requests.filter((url) => isManifest(url)).length, 0);
      const requested = page.waitForRequest((request) => isManifest(request.url()), { timeout: 30000 });
      await page.getByRole("button", { name: "Up", exact: true }).click();
      await requested;
      release();
      await page.getByText("Walking Commuter", { exact: true }).first().waitFor({ timeout: 90000 });
      assert.equal(requests.filter((url) => isManifest(url)).length, 1);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine, manifestRequests: 1, navigation: "category" }));
      await page.close();
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
