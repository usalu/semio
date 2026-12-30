/** 🪶️ Verifies the production workspace chunk stays cold until intent and opens on demand. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [, , origin, chunk, browserName] = process.argv;
  assert(origin && chunk, "Usage: node workspace-intent.cjs origin workspace-chunk [webkit]");
  const browser = browserName === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    for (const saveData of [false, true]) {
      const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US" });
      try {
        if (saveData) await context.addInitScript(() => Object.defineProperty(navigator, "connection", { configurable: true, value: { saveData: true } }));
        const page = await context.newPage();
        const errors = [];
        const calls = [];
        const matches = (request) => decodeURI(new URL(request.url()).pathname).endsWith("/" + chunk);
        page.on("pageerror", (error) => errors.push(error.message));
        page.on("request", (request) => { if (matches(request)) calls.push(request.url()); });
        await page.goto(origin);
        const link = page.locator('[data-staffage-preload="workspace:playground"]:visible').first();
        await link.waitFor();
        assert.equal(calls.length, 0);
        const pane = page.locator('[data-stage]');
        assert.equal(await pane.count(), 0);
        if (saveData) {
          await link.hover();
          await page.waitForTimeout(300);
          assert.equal(calls.length, 0);
        } else {
          const warming = page.waitForRequest(matches);
          await link.hover();
          await warming;
          assert.equal(await pane.count(), 0);
        }
        await link.click();
        await pane.filter({ visible: true }).waitFor().catch(async (error) => {
          console.error(JSON.stringify({ saveData, url: page.url(), body: (await page.locator("main").textContent())?.slice(0, 1000), errors }));
          throw error;
        });
        assert.equal(calls.length, 1);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ saveData, requests: calls.length, opened: true }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
