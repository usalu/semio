/** 🪶️ Ensures detail exports load on intent and quick SVG is independent of the CAD capability probe. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", acceptDownloads: true });
  let unblock;
  const gate = new Promise((resolve) => { unblock = resolve; });
  const wasm = [];
  const problems = [];
  const panelModule = (request) => decodeURI(request.url()).includes(process.argv[3] ?? "/📤️export-panel/");
  const modules = [];
  try {
    page.on("pageerror", (error) => problems.push(error.message));
    page.on("request", (request) => { if (panelModule(request)) modules.push(request.url()); });
    await page.route(/staffage_dwg[^/]*\.wasm/u, async (route) => { wasm.push(route.request().url()); await gate; await route.continue(); });
    await page.goto(new URL("#/humans/walking-commuter", process.argv[2]).href);
    const button = page.locator('[data-staffage-preload="export:asset"]');
    await button.waitFor();
    assert.deepEqual(wasm, []);
    assert.deepEqual(modules, []);
    const warming = page.waitForRequest(panelModule);
    await button.hover();
    await warming;
    assert.deepEqual(wasm, []);
    await button.click();
    const quick = page.getByRole("button", { name: "Quick export SVG", exact: true });
    const waiting = page.waitForEvent("download");
    await quick.click();
    const file = await waiting;
    assert.equal(await file.failure(), null);
    assert.match(file.suggestedFilename(), /\.svg$/u);
    assert.equal(wasm.length, 1);
    assert.deepEqual(problems, []);
    console.log(JSON.stringify({ earlyEncoderRequests: 0, intentModuleRequests: modules.length, svgBeforeEncoder: true }));
  } finally {
    unblock();
    await browser.close();
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
