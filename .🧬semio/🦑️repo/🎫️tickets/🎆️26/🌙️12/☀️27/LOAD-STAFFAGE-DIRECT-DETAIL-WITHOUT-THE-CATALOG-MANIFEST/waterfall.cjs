/** ⏱️ Cold direct-detail timing and encoded request bytes with fixed network/CPU limits. */
const { chromium } = require("playwright");
(async () => {
  const origin = process.argv[2];
  if (!origin) throw new Error("Pass the static site origin");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, locale: "en-US" });
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750 });
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.addInitScript(() => {
      new MutationObserver(() => {
        for (const [name, selector] of [["controls", '[aria-controls="asset-export"]'], ["stage", '[data-model-stage][data-asset="walking-commuter"]'], ["ready", '[data-model-stage][data-asset="walking-commuter"][data-state="ready"]']]) {
          if (!performance.getEntriesByName(name).length && document.querySelector(selector)) performance.mark(name);
        }
      }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
    });
    await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "commit" });
    await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 120000 });
    console.log(JSON.stringify(await page.evaluate(() => ({ marks: performance.getEntriesByType("mark").map((entry) => [entry.name, Math.round(entry.startTime)]), resources: performance.getEntriesByType("resource").filter((entry) => new URL(entry.name).pathname.endsWith(".js")).map((entry) => ({ name: decodeURIComponent(new URL(entry.name).pathname), start: Math.round(entry.startTime), end: Math.round(entry.responseEnd), bytes: entry.encodedBodySize })).sort((a, b) => a.start - b.start) }))));
    await context.close();
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
