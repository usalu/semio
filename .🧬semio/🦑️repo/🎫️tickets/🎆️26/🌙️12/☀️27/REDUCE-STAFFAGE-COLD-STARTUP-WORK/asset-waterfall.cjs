/** 💧️ Records the request order of a cold direct asset address under the mobile link profile. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const [origin, route = "#/humans/walking-commuter"] = process.argv.slice(2);
  assert(origin);
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
    const page = await context.newPage();
    const network = await context.newCDPSession(page);
    await network.send("Network.enable");
    await network.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
    await network.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.goto(new URL(route, origin).href, { waitUntil: "commit" });
    await page.locator('[aria-controls="asset-export"]:visible').first().waitFor({ timeout: 90000 });
    const sample = await page.evaluate(() => ({
      readyMs: Math.round(performance.now()),
      requests: performance.getEntriesByType("resource").map(item => ({
        path: decodeURI(new URL(item.name).pathname),
        initiator: item.initiatorType,
        startMs: Math.round(item.startTime),
        responseMs: Math.round(item.responseEnd),
        bytes: item.encodedBodySize,
      })),
    }));
    console.log(JSON.stringify(sample, null, 2));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
