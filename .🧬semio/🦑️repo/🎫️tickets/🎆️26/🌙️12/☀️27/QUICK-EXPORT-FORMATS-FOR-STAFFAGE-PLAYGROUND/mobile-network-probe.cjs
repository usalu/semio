/** 📱️ Times cold navigation in mobile Chromium with compressed responses and a fixed network profile. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const [origin, count = 3] = process.argv.slice(2);
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const routes = {
      "#/": 'a[href="#/humans"]:visible',
      "#/humans/walking-commuter": '[aria-controls="asset-export"]:visible',
      "#/playground/plan": '[data-stage="plan"]:visible',
    };
    for (const [route, ready] of Object.entries(routes)) {
      for (let run = 1; run <= Number(count); run++) {
        const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
        try {
          const page = await context.newPage();
          const network = await context.newCDPSession(page);
          await network.send("Network.enable");
          await network.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
          await network.send("Emulation.setCPUThrottlingRate", { rate: 4 });
          const errors = [];
          page.on("pageerror", error => errors.push(error.message));
          await page.goto(new URL(route, origin).href, { waitUntil: "commit" });
          await page.locator(ready).first().waitFor({ timeout: 90000 });
          const sample = await page.evaluate(() => {
            const navigation = performance.getEntriesByType("navigation")[0];
            const modules = performance.getEntriesByType("resource").filter(resource => new URL(resource.name).pathname.endsWith(".js"));
            const captured = performance.getEntriesByType("resource").reduce((sum, item) => sum + item.encodedBodySize, 0);
            return { readyMs: Math.round(performance.now()), htmlBytes: navigation.encodedBodySize, jsBytes: modules.reduce((sum, item) => sum + item.encodedBodySize, 0), resourceBytes: captured };
          });
          assert(sample.htmlBytes < 110000, "The network probe requires the staged HTML to be compressed");
          assert.deepEqual(errors, []);
          console.log(JSON.stringify({ route, run, ...sample }));
        } finally { await context.close(); }
      }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
