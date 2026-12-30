/** 🔬️ Verifies the asset viewer runtime is deferred and warms only when navigation warrants it. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, chunk, engine = "chromium"] = process.argv.slice(2);
  assert(origin && chunk);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    for (const saveData of [false, true]) {
      const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US" });
      try {
        if (saveData) await context.addInitScript(() => Object.defineProperty(navigator, "connection", { configurable: true, value: { saveData: true } }));
        const page = await context.newPage();
        const errors = [];
        const requests = [];
        const matches = request => decodeURI(new URL(request.url()).pathname).endsWith("/" + chunk);
        page.on("pageerror", error => errors.push(error.message));
        page.on("request", request => { if (matches(request)) requests.push(request.url()); });
        await page.goto(new URL("#/humans", origin).href);
        const link = page.getByRole("link", { name: "Walking Commuter", exact: true });
        await link.waitFor();
        assert.equal(requests.length, 0, "The category must not load the asset viewer runtime");
        const opened = page.locator('[aria-controls="asset-export"]');
        if (saveData) {
          await link.hover();
          await page.waitForTimeout(300);
          assert.equal(requests.length, 0);
        } else {
          const preload = page.waitForRequest(matches);
          await link.hover();
          await preload;
          assert.equal(await opened.count(), 0);
        }
        await link.click();
        await opened.waitFor();
        assert.equal(requests.length, 1);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, saveData, requests: requests.length }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
