/** 🧭️ Checks non-default and unavailable selected scales on an exact package. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
const origin = process.argv[2];
const manifest = process.argv[3];
assert(origin && manifest, "Pass the exact origin and manifest path");

(async () => {
  for (const [name, engine, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await engine.launch({ headless: true, ...options });
    try {
      for (const [scale, state] of [[50, "ready"], [999, "unavailable"]]) {
        const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US" });
        const requests = [], errors = [];
        page.on("request", (request) => requests.push(decodeURIComponent(new URL(request.url()).pathname)));
        page.on("pageerror", (error) => errors.push(error.message));
        await page.goto(`${origin}/#/humans/walking-commuter?vp=model&scale=${scale}`, { waitUntil: "commit" });
        await page.locator(`[data-model-stage][data-asset="walking-commuter"][data-state="${state}"]:visible`).first().waitFor({ timeout: 90000 });
        const parts = requests.filter((path) => /\/staffage-volume-\d+-[^/]+\.json$/u.test(path));
        assert.deepEqual(errors, []);
        assert.equal(requests.includes(decodeURIComponent(manifest)), false);
        if (scale === 50) { assert.equal(parts.length, 1); assert.match(parts[0], /staffage-volume-50-/u); }
        else assert.deepEqual(parts, []);
        console.log(JSON.stringify({ engine: name, scale, state, parts }));
        await page.context().close();
      }
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
