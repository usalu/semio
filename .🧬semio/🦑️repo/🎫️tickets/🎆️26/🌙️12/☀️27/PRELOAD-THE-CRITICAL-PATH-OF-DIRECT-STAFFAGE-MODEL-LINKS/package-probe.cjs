/** 🌐️ Checks the sealed preload, its normal fallback, and isolation across routes. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18794";
const expected = new URL(process.argv[3] ?? "/assets/🔣️.json-CIAybpKE.js", origin);
const isIndex = (url) => new URL(url).pathname.includes("/assets/staffage-model-heads-");
const isHead = (url) => new URL(url).pathname === expected.pathname;
const fullPath = process.argv[4] ? new URL(process.argv[4], origin).pathname : undefined;
const isFull = (url) => new URL(url).pathname === fullPath;
const isVolume = (url) => /\/assets\/staffage-volume-\d+-/u.test(new URL(url).pathname);
const stage = '[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible';
const model = "/#/humans/walking-commuter?vp=model";

async function exercise(browser, engine, scenario) {
  const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: engine === "webkit" ? "de-DE" : "en-US", hasTouch: true });
  const sequence = [];
  const errors = [];
  const replacements = [];
  page.on("framenavigated", (frame) => { if (frame === page.mainFrame() && frame.url().includes("__staffage_recovery-")) replacements.push(frame.url()); });
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (request) => {
    const url = request.url();
    if (isIndex(url) || isHead(url) || isVolume(url) || isFull(url)) sequence.push({ path: decodeURIComponent(new URL(url).pathname), type: isIndex(url) ? "index" : isHead(url) ? "head" : isVolume(url) ? "volume" : "full" });
  });
  try {
    if (scenario === "save-data") await page.addInitScript(() => Object.defineProperty(navigator, "connection", { configurable: true, value: { saveData: true } }));
    if (scenario === "lookup-fault") await page.route(/\/assets\/staffage-model-heads-/u, (route) => route.abort());
    if (scenario === "head-fault") await page.route((url) => isHead(url.href), (route) => route.abort("failed"));
    await page.goto(origin + (scenario === "home" ? "/#/" : scenario === "drawing" ? "/#/humans/walking-commuter" : model), { waitUntil: "domcontentloaded" });
    if (scenario === "home") await page.locator("main").first().waitFor();
    else if (scenario === "drawing") await page.locator('[data-staffage-figure][data-asset="walking-commuter"]:visible').first().waitFor({ timeout: 90000 });
    else await page.locator(stage).first().waitFor({ timeout: 90000 });
    const indexes = sequence.filter(({ type }) => type === "index");
    const heads = sequence.filter(({ type }) => type === "head");
    const volumes = sequence.filter(({ type }) => type === "volume");
    const shouldHint = scenario === "model" || scenario === "lookup-fault" || scenario === "head-fault";
    assert.equal(indexes.length, shouldHint ? 1 : 0, JSON.stringify({ scenario, sequence }));
    if (shouldHint) assert.match(indexes[0].path, /staffage-model-heads-humans-[a-f0-9]{16}\.json$/u);
    if (scenario === "home" || scenario === "drawing") {
      assert.equal(heads.length, 0);
      assert.equal(volumes.length, 0);
    } else if (scenario === "head-fault") {
      assert(heads.length >= 1 && heads.length <= 2, JSON.stringify({ scenario, sequence }));
      assert.equal(sequence.filter(({ type }) => type === "full").length, 1);
      assert.equal(volumes.length, 0);
    } else {
      assert.equal(heads.length, 1);
      assert.equal(volumes.length, 1);
      assert.match(volumes[0].path, /staffage-volume-100-/u);
    }
    const hrefs = await page.locator('head > link[rel="modulepreload"]').evaluateAll((links) => links.map((link) => link.href));
    assert.equal(hrefs.includes(expected.href), scenario === "model" || scenario === "head-fault");
    assert.deepEqual(replacements, []);
    assert.deepEqual(errors, []);
    if (scenario === "model") {
      const timing = await page.evaluate(({ expectedPath }) => {
        const entries = performance.getEntriesByType("resource");
        const index = entries.find((resource) => resource.name.includes("/assets/staffage-model-heads-humans-"));
        const head = entries.find((resource) => new URL(resource.name).pathname === expectedPath);
        return { indexStart: Math.round(index.startTime), headStart: Math.round(head.startTime) };
      }, { expectedPath: expected.pathname });
      assert(timing.headStart >= timing.indexStart);
      console.log(JSON.stringify({ engine, scenario, ...timing, sequence }));
    } else console.log(JSON.stringify({ engine, scenario, sequence }));
  } finally { await page.context().close(); }
}

(async () => {
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      for (const scenario of ["model", "home", "drawing", "save-data", "lookup-fault", ...(fullPath ? ["head-fault"] : [])]) await exercise(browser, engine, scenario);
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
