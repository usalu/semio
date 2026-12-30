/** ⚡ Compares route-specific early module and selected-data discovery on one sealed build. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18843";
const repetitions = Number(process.env.STAFFAGE_EARLY_SAMPLES ?? 2);
const variants = (process.argv[3] ?? "none,head,volume,both,detail").split(",");
const head = "/assets/🔣️.json-CIAybpKE.js";
const volume = "/assets/staffage-volume-100-D29UMhSl.json";
const stage = '[data-model-stage][data-asset="walking-commuter"]';
const address = origin + "/#/humans/walking-commuter?vp=model";

async function sample(browser, variant, detail) {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  try {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
    await cdp.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.addInitScript(({ variant, head, detail, volume, stage }) => {
      const moments = [["controls", '[aria-controls="asset-export"]'], ["ready", stage + '[data-state="ready"]']];
      let started = false;
      const check = () => {
        if (!started && document.head) {
          started = true;
          const preload = (path, rel, as) => {
            const link = document.createElement("link");
            link.rel = rel;
            link.href = path;
            link.crossOrigin = "anonymous";
            if (as) link.as = as;
            document.head.append(link);
          };
          if (variant === "head" || variant === "both") preload(head, "modulepreload");
          if (variant === "volume" || variant === "both") preload(volume, "preload", "fetch");
          if (variant === "detail") preload(detail, "modulepreload");
        }
        for (const [name, selector] of moments) {
          if (!performance.getEntriesByName(name, "mark").length && document.querySelector(selector)) performance.mark(name);
        }
      };
      new MutationObserver(check).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
      check();
    }, { variant, head, detail, volume, stage });
    await page.goto(address, { waitUntil: "commit" });
    await page.locator(stage + '[data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
    assert.deepEqual(errors, []);
    return await page.evaluate(({ head, detail, volume }) => {
      const marks = Object.fromEntries(performance.getEntriesByType("mark").map((mark) => [mark.name, Math.round(mark.startTime)]));
      const resources = performance.getEntriesByType("resource").map((entry) => ({
        path: decodeURIComponent(new URL(entry.name).pathname),
        start: Math.round(entry.startTime),
        end: Math.round(entry.responseEnd),
        bytes: entry.encodedBodySize,
        type: entry.initiatorType
      }));
      return {
        marks,
        selected: resources.filter(({ path }) => [head, decodeURI(detail), volume].includes(path)),
        transportBytes: resources.filter(({ path, end }) => /\.(js|json)$/u.test(path) && end <= marks.ready).reduce((sum, entry) => sum + entry.bytes, 0)
      };
    }, { head, detail, volume });
  } finally { await page.context().close(); }
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

(async () => {
  const response = await fetch(origin);
  const html = await response.text();
  const detail = html.match(/<meta name="staffage-asset-detail-module" content="([^"]+)"/u)?.[1];
  assert(detail);
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const results = new Map(variants.map((variant) => [variant, []]));
    for (let i = 0; i < repetitions; i++) {
      for (const variant of i % 2 ? [...variants].reverse() : variants) {
        const result = await sample(browser, variant, detail);
        results.get(variant).push(result);
        console.log(JSON.stringify({ variant, sample: i + 1, ...result }));
      }
    }
    for (const [variant, entries] of results) console.log(JSON.stringify({
      variant,
      controlsMedianMs: median(entries.map((entry) => entry.marks.controls)),
      readyMedianMs: median(entries.map((entry) => entry.marks.ready)),
      transportMedianBytes: median(entries.map((entry) => entry.transportBytes))
    }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
