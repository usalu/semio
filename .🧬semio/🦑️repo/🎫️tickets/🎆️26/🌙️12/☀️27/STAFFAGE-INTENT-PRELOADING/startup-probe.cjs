/** 🏁️ Measures cold localhost startup timings and loaded resources at mobile viewport size. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const versions = process.argv.slice(2);
  assert(versions.length > 0);
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    for (const base of versions) {
      for (const route of ["#/", "#/humans/walking-commuter"]) {
        const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US" });
        try {
          const page = await context.newPage();
          const cdp = await context.newCDPSession(page);
          await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
          await page.coverage.startJSCoverage();
          await page.goto(new URL(route, base).href, { waitUntil: "load" });
          const interactive = route === "#/" ? page.getByRole("navigation").filter({ visible: true }).first() : page.locator('[aria-controls="asset-export"]').filter({ visible: true }).first();
          await interactive.waitFor();
          const timing = await page.evaluate(() => {
            const navigation = performance.getEntriesByType("navigation")[0];
            const assets = performance.getEntriesByType("resource").map((resource) => ({ path: new URL(resource.name).pathname, bytes: resource.decodedBodySize }));
            return { readyMS: Math.round(performance.now()), htmlMS: Math.round(navigation.domContentLoadedEventEnd), contentMS: Math.round(performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? 0), assets };
          });
          const { assets, ...metrics } = timing;
          const coverage = await page.coverage.stopJSCoverage();
          const bytes = assets.reduce((sum, item) => sum + item.bytes, 0);
          const javascript = coverage.reduce((sum, item) => sum + (item.text?.length ?? item.source?.length ?? 0), 0);
          const used = coverage.reduce((sum, item) => sum + (item.ranges ?? []).reduce((total, range) => total + range.end - range.start, 0), 0);
          console.log(JSON.stringify({ base, route, ...metrics, requests: assets.length, transferredBodyBytes: bytes, jsCoverage: javascript > 0 ? Math.round(100 * used / javascript) : undefined, wasm: assets.filter((item) => item.path.endsWith(".wasm")).length }));
        } finally { await context.close(); }
      }
    }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
