/** 🏁️ Compares repeat cold-load resource and ready timings under fixed Chromium CPU throttling. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const origins = process.argv.slice(2);
  assert(origins.length > 0);
  const routes = {
    "#/": 'a[href="#/humans"]:visible',
    "#/humans/walking-commuter": 'button[aria-controls="asset-export"]:visible',
    "#/playground/plan": '[data-stage="plan"]:visible',
  };
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    for (const origin of origins) {
      for (const [route, locator] of Object.entries(routes)) {
        for (let run = 1; run <= 3; run++) {
          const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US" });
          try {
            const page = await context.newPage();
            const session = await context.newCDPSession(page);
            await session.send("Emulation.setCPUThrottlingRate", { rate: 4 });
            const errors = [];
            page.on("pageerror", error => errors.push(error.message));
            await page.goto(new URL(route, origin).href, { waitUntil: "domcontentloaded" });
            await page.locator(locator).first().waitFor();
            const sample = await page.evaluate(() => {
              const boot = performance.getEntriesByType("navigation")[0];
              const resources = performance.getEntriesByType("resource");
              const scripts = resources.filter(resource => new URL(resource.name).pathname.endsWith(".js"));
              return {
                readyMs: Math.round(performance.now()),
                domContentLoadedMs: Math.round(boot.domContentLoadedEventEnd),
                jsBytes: scripts.reduce((total, resource) => total + resource.decodedBodySize, 0),
                jsFiles: scripts.length,
              };
            });
            assert.deepEqual(errors, []);
            console.log(JSON.stringify({ origin, route, run, ...sample }));
          } finally { await context.close(); }
        }
      }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
