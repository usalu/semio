/** 📐️ Exercises actual navigation and export controls in portrait and landscape viewports. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  assert(origin);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    for (const [width, height, hasTouch] of [[320, 568, true], [844, 390, true], [768, 1024, true], [1024, 768, true], [2560, 1440, false]]) {
      const context = await browser.newContext({ viewport: { width, height }, hasTouch, locale: "en-US" });
      try {
        const page = await context.newPage();
        const errors = [];
        page.on("pageerror", error => errors.push(error.message));
        await page.goto(new URL("#/humans/walking-commuter", origin).href);
        const exportButton = page.locator('[aria-controls="asset-export"]:visible').first();
        await exportButton.waitFor();
        await exportButton.click();
        await page.locator('#asset-export:visible').first().waitFor();
        assert.equal(await exportButton.getAttribute("aria-expanded"), "true");
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
        await page.goto(new URL("#/playground/plan", origin).href);
        const plan = page.locator('[data-stage="plan"]').first();
        await plan.waitFor();
        const search = page.getByRole("searchbox", { name: "Search assets" });
        await search.fill("Walking Commuter");
        await page.getByRole("button", { name: /^Walking Commuter/ }).first().click();
        const placement = plan.locator("button[data-placement]").first();
        await placement.waitFor();
        await placement.focus();
        await page.keyboard.press("Shift+F10");
        const menu = page.getByRole("menu", { name: "Placement actions" });
        await menu.waitFor();
        const box = await menu.boundingBox();
        assert(box && box.x >= 0 && box.y >= 0 && box.x + box.width <= width + 1 && box.y + box.height <= height + 1);
        await page.keyboard.press("Escape");
        assert(await placement.evaluate(element => element === document.activeElement));
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, width, height, hasTouch }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
