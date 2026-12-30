/** 📊️ Compares selected volume timing to viewer attachment and first frame. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const origins = process.argv.slice(2);
assert(origins.length, "Pass one or more exact release origins");
const samples = Number(process.env.STAFFAGE_BENCH_SAMPLES ?? 3);
const stage = '[data-model-stage][data-asset="walking-commuter"]';
const median = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];

async function sample(browser, origin) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  try {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
    await cdp.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.addInitScript((selector) => {
      const mark = (name, query) => { if (!performance.getEntriesByName(name, "mark").length && document.querySelector(query)) performance.mark(name); };
      new MutationObserver(() => {
        mark("controls", '[aria-controls="asset-export"]');
        mark("viewer", selector);
        mark("ready", selector + '[data-state="ready"]');
      }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
    }, stage);
    await page.goto(origin.replace(/\/$/u, "") + "/#/humans/walking-commuter?vp=model", { waitUntil: "commit" });
    await page.locator(stage + '[data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
    const data = await page.evaluate(() => {
      const marks = Object.fromEntries(performance.getEntriesByType("mark").map(({ name, startTime }) => [name, Math.round(startTime)]));
      const volumes = performance.getEntriesByType("resource").filter(({ name }) => /\/staffage-volume-\d+-[^/]+\.json$/u.test(new URL(name).pathname)).map(({ name, startTime, requestStart, responseEnd, encodedBodySize }) => ({ path: decodeURIComponent(new URL(name).pathname), start: Math.round(startTime), request: Math.round(requestStart), end: Math.round(responseEnd), bytes: encodedBodySize }));
      return { marks, volumes };
    });
    assert.deepEqual(errors, []);
    assert.equal(data.volumes.length, 1);
    assert.match(data.volumes[0].path, /staffage-volume-100-/u);
    return data;
  } finally { await page.context().close(); }
}

(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  const results = new Map(origins.map((origin) => [origin, []]));
  try {
    for (let i = 0; i < samples; i++) for (const origin of (i % 2 ? [...origins].reverse() : origins)) {
      const result = await sample(browser, origin);
      results.get(origin).push(result);
      console.log(JSON.stringify({ origin, sample: i + 1, ...result }));
    }
    for (const [origin, values] of results) console.log(JSON.stringify({ origin, median: { controls: median(values.map((v) => v.marks.controls)), viewer: median(values.map((v) => v.marks.viewer)), volumeStart: median(values.map((v) => v.volumes[0].start)), volumeEnd: median(values.map((v) => v.volumes[0].end)), ready: median(values.map((v) => v.marks.ready)) } }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
