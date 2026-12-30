/** 🔍️ Profiles cold model phase changes, resource timings and main-thread CPU samples. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const origin = process.argv[2];
assert(origin, "Pass an exact package origin");
const stage = '[data-model-stage][data-asset="walking-commuter"]';

(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
  try {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
    await cdp.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await cdp.send("Performance.enable");
    await cdp.send("Profiler.enable");
    await cdp.send("Profiler.setSamplingInterval", { interval: 1000 });
    await page.addInitScript((selector) => {
      window.modelPhases = [];
      let prior = "";
      new MutationObserver(() => {
        const element = document.querySelector(selector);
        if (!element) return;
        const message = element.querySelector(".semio-stage-progress span")?.textContent?.replace(/\s*·\s*\d+\s*%.*$/u, "") ?? "";
        const state = element.getAttribute("data-state");
        const key = `${state}|${message}`;
        if (key !== prior) { prior = key; window.modelPhases.push({ time: Math.round(performance.now()), state, message }); }
      }).observe(document, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["data-state"] });
    }, stage);
    await cdp.send("Profiler.start");
    await page.goto(origin.replace(/\/$/u, "") + "/#/humans/walking-commuter?vp=model", { waitUntil: "commit" });
    const now = await page.evaluate(() => performance.now());
    const metrics = await cdp.send("Performance.getMetrics");
    const offsetMs = metrics.metrics.find(({ name }) => name === "Timestamp").value * 1000 - now;
    await page.locator(stage + '[data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
    const browserData = await page.evaluate(() => ({ phases: window.modelPhases, resources: performance.getEntriesByType("resource").map(({ name, initiatorType, startTime, requestStart, responseEnd, encodedBodySize }) => ({ path: decodeURIComponent(new URL(name).pathname), type: initiatorType, start: Math.round(startTime), request: Math.round(requestStart), end: Math.round(responseEnd), bytes: encodedBodySize })) }));
    const { profile } = await cdp.send("Profiler.stop");
    const ready = browserData.phases.findLast(({ state }) => state === "ready").time;
    const volume = browserData.resources.find(({ path }) => /\/staffage-volume-100-/u.test(path));
    assert(volume);
    const nodes = new Map(profile.nodes.map((node) => [node.id, node]));
    const sums = new Map();
    let time = profile.startTime;
    for (let i = 0; i < profile.samples.length; i++) {
      const duration = profile.timeDeltas[i];
      time += duration;
      const relative = time / 1000 - offsetMs;
      if (relative < volume.end || relative > ready) continue;
      const frame = nodes.get(profile.samples[i]).callFrame;
      const key = `${frame.functionName || "(anonymous)"} ${frame.url ? decodeURIComponent(new URL(frame.url).pathname) : ""}:${frame.lineNumber + 1}:${frame.columnNumber + 1}`;
      sums.set(key, (sums.get(key) ?? 0) + duration / 1000);
    }
    const hot = [...sums].sort((a, b) => b[1] - a[1]).slice(0, 20).map(([frame, ms]) => ({ frame, ms: Math.round(ms) }));
    console.log(JSON.stringify({ origin, volume, ready, phases: browserData.phases, lateResources: browserData.resources.filter(({ end }) => end >= volume.end - 500 && end <= ready), mainThreadSamples: hot }, null, 2));
  } finally { await page.context().close(); await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
