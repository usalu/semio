/** 📊️ Compares cold detail loading, including transferred volume JSON, under one throttled profile. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const origins = process.argv.slice(2);
assert(origins.length > 0, "Pass old and new release origins");
const repetitions = Number(process.env.STAFFAGE_BENCH_SAMPLES ?? 3);
const filename = (url) => new URL(url).pathname;
const selectedVolume = (url) => /(?:\/staffage-volume-\d+-[^/]+\.json$|\/@staffage-volume\/)/u.test(filename(url));
const model = '[data-model-stage][data-asset="walking-commuter"]';

async function measure(browser, origin) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  try {
    const devtools = await page.context().newCDPSession(page);
    await devtools.send("Network.enable");
    await devtools.send("Network.setCacheDisabled", { cacheDisabled: true });
    await devtools.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
    await devtools.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.addInitScript((stage) => {
      const moments = [["controls", '[aria-controls="asset-export"]'], ["ready", stage + '[data-state="ready"]']];
      const check = () => {
        for (const [name, selector] of moments) {
          if (performance.getEntriesByName(name, "mark").length === 0 && document.querySelector(selector)) performance.mark(name);
        }
      };
      new MutationObserver(check).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
    }, model);
    await page.goto(origin.replace(/\/$/u, "") + "/#/humans/walking-commuter?vp=model", { waitUntil: "commit" });
    await page.locator(model + '[data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
    const data = await page.evaluate(() => {
      const marks = Object.fromEntries(performance.getEntriesByType("mark").map((mark) => [mark.name, Math.round(mark.startTime)]));
      const ready = performance.getEntriesByName("ready", "mark")[0].startTime;
      const resources = [...performance.getEntriesByType("navigation"), ...performance.getEntriesByType("resource")]
        .filter((entry) => entry.responseEnd <= ready)
        .map((entry) => ({ name: entry.name, bytes: entry.encodedBodySize }));
      return { marks, resources };
    });
    assert.deepEqual(errors, []);
    const total = (list) => list.reduce((sum, entry) => sum + entry.bytes, 0);
    const script = data.resources.filter((entry) => filename(entry.name).endsWith(".js"));
    const volumes = data.resources.filter((entry) => selectedVolume(entry.name));
    return {
      marks: data.marks,
      javascriptBytes: total(script),
      volumeBytes: total(volumes),
      documentAndResourceBytes: total(data.resources),
      volumes: volumes.map(({ name, bytes }) => ({ path: decodeURIComponent(filename(name)), bytes })),
    };
  } finally { await page.context().close(); }
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const measurements = new Map(origins.map((origin) => [origin, []]));
    for (let index = 0; index < repetitions; index++) {
      for (const origin of (index % 2 === 0 ? origins : [...origins].reverse())) {
        const sample = await measure(browser, origin);
        measurements.get(origin).push(sample);
        console.log(JSON.stringify({ origin, sample: index + 1, ...sample }));
      }
    }
    for (const [origin, entries] of measurements) {
      console.log(JSON.stringify({
        origin,
        samples: entries.length,
        readyMedianMs: median(entries.map((sample) => sample.marks.ready)),
        controlMedianMs: median(entries.map((sample) => sample.marks.controls)),
        modelTransportMedianBytes: median(entries.map((sample) => sample.javascriptBytes + sample.volumeBytes)),
        totalMedianBytes: median(entries.map((sample) => sample.documentAndResourceBytes)),
      }));
    }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
