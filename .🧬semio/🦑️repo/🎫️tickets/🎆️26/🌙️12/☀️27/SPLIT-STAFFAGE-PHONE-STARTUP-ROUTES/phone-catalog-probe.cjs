/** 📱️ Checks that a phone overview omits desktop and catalog code until navigation requires it. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, desktop, catalog, engine = "chromium"] = process.argv.slice(2);
  assert(origin && desktop && catalog);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    for (const saveData of [false, true]) {
      const context = await browser.newContext({ viewport: { width: 390, height: 844 }, locale: "en-US" });
      try {
        if (saveData) await context.addInitScript(() => Object.defineProperty(navigator, "connection", { configurable: true, value: { saveData: true } }));
        const page = await context.newPage();
        const errors = [];
        const requests = [];
        const matches = (file, request) => decodeURI(new URL(request.url()).pathname).endsWith("/" + file);
        const count = file => requests.filter(request => matches(file, request)).length;
        page.on("pageerror", error => errors.push(error.message));
        page.on("request", request => requests.push(request));
        await page.goto(origin);
        const category = page.locator('a[href="#/humans"]:visible').first();
        await category.waitFor();
        assert.equal(count(desktop), 0, "A phone overview must not download the desktop overview");
        assert.equal(count(catalog), 0, "A phone overview must not download catalog routes");
        assert.match(await category.locator("use").first().getAttribute("href"), /\/staffage-overview-phone\.svg#staffage-still-humans$/);
        if (saveData) {
          await category.hover();
          await page.waitForTimeout(300);
          assert.equal(count(catalog), 0);
        } else {
          const preload = page.waitForRequest(request => matches(catalog, request));
          await category.hover();
          await preload;
          assert.equal(await page.locator("[data-staffage-asset-list]").count(), 0);
        }
        await category.click();
        await page.locator("[data-staffage-asset-list]").waitFor();
        assert.equal(count(desktop), 0);
        assert.equal(count(catalog), 1);
        assert.equal(count("staffage-overview.svg"), 0);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, saveData, desktopRequests: count(desktop), catalogRequests: count(catalog) }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
