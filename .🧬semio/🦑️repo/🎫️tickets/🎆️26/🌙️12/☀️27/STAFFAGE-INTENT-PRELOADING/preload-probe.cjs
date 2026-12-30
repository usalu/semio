/** 🧊️ Verifies that 3D intent warms code without mounting a model. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

async function check(browser, base, saveData, chunk) {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 390, height: 844 } });
  try {
    if (saveData) await context.addInitScript(() => Object.defineProperty(navigator, "connection", { configurable: true, value: { saveData: true } }));
    const page = await context.newPage();
    const model = (request) => decodeURIComponent(request.url()).includes(chunk ?? "/🧊️spatial/⚛️figure/");
    const requests = [];
    page.on("request", (request) => { if (model(request)) requests.push(request.url()); });
    await page.goto(base + "#/humans/walking-commuter", { waitUntil: "domcontentloaded" });
    await page.locator("summary").filter({ hasText: /^Viewer controls$/ }).click({ timeout: 25000 });
    const control = page.locator('button[data-staffage-preload="model:figure"]:visible').first();
    await control.waitFor({ timeout: 25000 });
    assert.equal(requests.length, 0);
    if (saveData) {
      await control.hover();
      await page.waitForTimeout(300);
      assert.equal(requests.length, 0);
    } else {
      const request = page.waitForRequest(model, { timeout: 5000 });
      await control.hover();
      await request;
    }
    assert.equal(await control.getAttribute("aria-checked"), "false");
    console.log(JSON.stringify({ saveData, requests: requests.length, modelSelected: false }));
  } finally { await context.close(); }
}

(async () => {
  assert(process.argv[2], "Usage: node preload-probe.cjs URL");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    await check(browser, process.argv[2], false, process.argv[3]);
    await check(browser, process.argv[2], true, process.argv[3]);
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
