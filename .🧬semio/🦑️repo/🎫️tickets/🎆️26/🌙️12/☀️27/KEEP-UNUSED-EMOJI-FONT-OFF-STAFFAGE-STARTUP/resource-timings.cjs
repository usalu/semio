/** 🔦️ Records the largest settled resources around the first model frame. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { parse } = require("opentype.js");
const { chromium } = require("playwright");

(async () => {
  const origin = process.argv[2];
  assert(origin);
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true });
    if (process.env.EMOJI_RANGE) {
      const fontPath = "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf";
      const codepoints = Object.keys(parse(Uint8Array.from(readFileSync(fontPath)).buffer).tables.cmap.glyphIndexMap).map(Number).sort((a, b) => a - b);
      const ranges = [];
      for (const point of codepoints) {
        const last = ranges.at(-1);
        if (last && last[1] + 1 === point) last[1] = point;
        else ranges.push([point, point]);
      }
      const unicodeRange = ranges.map(([first, last]) => "U+" + first.toString(16) + (first === last ? "" : "-" + last.toString(16))).join(",");
      await page.route(/\/assets\/[^/]+\.css$/u, async (route) => {
        const response = await route.fetch();
        const body = await response.text();
        const matched = /@font-face\{[^}]*font-family:Noto Emoji;[^}]*\}/u;
        assert(matched.test(body), "Expected built palette emoji declaration");
        const css = process.env.EMOJI_RANGE === "on" ? body.replace(matched, (font) => font.slice(0, -1) + ";unicode-range:" + unicodeRange + "}") : body;
        const headers = response.headers();
        delete headers["content-encoding"];
        delete headers["content-length"];
        await route.fulfill({ status: response.status(), headers, body: css });
      });
    }
    const network = await page.context().newCDPSession(page);
    await network.send("Network.enable");
    if (process.env.BLOCK_FULL_EMOJI === "1") {
      await network.send("Network.setBlockedURLs", { urls: ["*noto-emoji*complete*compressed.woff2"] });
    }
    await network.send("Network.setCacheDisabled", { cacheDisabled: true });
    await network.send("Network.emulateNetworkConditions", { offline: false, latency: 150, downloadThroughput: 200000, uploadThroughput: 93750, connectionType: "cellular4g" });
    await network.send("Emulation.setCPUThrottlingRate", { rate: 4 });
    await page.addInitScript(() => {
      performance.setResourceTimingBufferSize(1000);
      const stage = '[data-model-stage][data-asset="walking-commuter"][data-state="ready"]';
      const observer = new MutationObserver(() => {
        if (document.querySelector(stage)) {
          performance.mark("model-ready");
          observer.disconnect();
        }
      });
      observer.observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-state"] });
    });
    await page.goto(new URL("/#/humans/walking-commuter?vp=model", origin).href, { waitUntil: "commit" });
    await page.waitForFunction(() => performance.getEntriesByName("model-ready").length > 0, null, { timeout: 90000 });
    await page.waitForLoadState("networkidle");
    const result = await page.evaluate(() => {
      const ready = performance.getEntriesByName("model-ready")[0].startTime;
      const resources = performance.getEntriesByType("resource").map((entry) => ({
        file: decodeURIComponent(new URL(entry.name).pathname),
        type: entry.initiatorType,
        bytes: entry.encodedBodySize,
        start: Math.round(entry.startTime),
        end: Math.round(entry.responseEnd),
      }));
      resources.sort((a, b) => b.bytes - a.bytes);
      const settledBytes = resources.reduce((sum, entry) => sum + entry.bytes, 0);
      const readyBytes = resources.reduce((sum, entry) => sum + (entry.end <= ready ? entry.bytes : 0), 0);
      return { ready: Math.round(ready), readyBytes, settledBytes, largest: resources.slice(0, 15) };
    });
    if (process.env.RECORD_GLYPHS === "1") {
      await network.send("DOM.enable");
      await network.send("CSS.enable");
      const { root } = await network.send("DOM.getDocument");
      const { nodeIds } = await network.send("DOM.querySelectorAll", { nodeId: root.nodeId, selector: "body *" });
      result.emojiNodes = [];
      const families = new Set();
      for (const nodeId of nodeIds) {
        const { fonts } = await network.send("CSS.getPlatformFontsForNode", { nodeId });
        for (const font of fonts) families.add(font.familyName);
        const emoji = fonts.find(({ familyName }) => familyName.includes("Emoji"));
        if (!emoji) continue;
        const { object } = await network.send("DOM.resolveNode", { nodeId });
        const { result: node } = await network.send("Runtime.callFunctionOn", {
          objectId: object.objectId,
          functionDeclaration: "function () { return { element: this.tagName, text: this.textContent.slice(0, 170), title: this.getAttribute('aria-label'), glyphs: Array.from(this.childNodes).filter(node => node.nodeType === 3).map(node => node.textContent) }; }",
          returnByValue: true,
        });
        result.emojiNodes.push({ ...node.value, count: emoji.glyphCount, family: emoji.familyName, postScriptName: emoji.postScriptName });
        await network.send("Runtime.releaseObject", { objectId: object.objectId });
      }
      result.families = [...families].sort();
      result.loaded = await page.evaluate(() => [...document.fonts].filter(font => font.status === "loaded").map(({ family }) => family));
    }
    console.log(JSON.stringify(result, null, 2));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
