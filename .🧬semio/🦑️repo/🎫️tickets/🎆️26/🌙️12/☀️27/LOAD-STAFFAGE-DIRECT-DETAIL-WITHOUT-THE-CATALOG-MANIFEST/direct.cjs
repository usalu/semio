/** 🚀️ Verifies direct detail while the manifest is unavailable. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
const isManifest = (url) => process.argv[3] ? new URL(url).pathname === new URL(process.argv[3], process.argv[2]).pathname : decodeURIComponent(url).includes("staffage-document:") && decodeURIComponent(url).includes("/🗂️catalog/🔣️.json.mjs");
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18825";
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      for (const [name, width, locale] of [["phone-en", 390, "en-US"], ["desktop-de", 1280, "de-DE"]]) {
        const page = await browser.newPage({ viewport: { width, height: 900 }, locale });
        const requests = [], errors = [];
        page.on("request", (request) => requests.push(decodeURIComponent(request.url())));
        page.on("pageerror", (error) => errors.push(error.message));
        await page.route("**/*", (route) => isManifest(route.request().url()) ? route.abort() : route.continue());
        await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
        try {
          await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
          assert.equal(requests.filter((url) => isManifest(url)).length, 0);
          assert.match(await page.title(), locale.startsWith("de") ? /Pendler zu Fuß/ : /Walking Commuter/);
          assert((await page.getByText(locale.startsWith("de") ? "Pendler zu Fuß" : "Walking Commuter", { exact: true }).count()) > 0);
          assert.deepEqual(errors, []);
          const assetRequests = requests.filter((url) => process.argv[4] ? new URL(url).pathname === new URL(process.argv[4], origin).pathname : url.includes("walking-commuter") && url.includes("staffage-asset")).length;
          assert.equal(assetRequests, 1);
          console.log(JSON.stringify({ engine, device: name, manifestRequests: 0, assetRequests, title: await page.title() }));
        } catch (error) {
          console.error(JSON.stringify({ engine, device: name, title: await page.title(), text: (await page.locator("body").innerText()).slice(0, 1600), manifest: requests.filter((url) => isManifest(url)), errors }));
          throw error;
        } finally { await page.close(); }
      }
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
