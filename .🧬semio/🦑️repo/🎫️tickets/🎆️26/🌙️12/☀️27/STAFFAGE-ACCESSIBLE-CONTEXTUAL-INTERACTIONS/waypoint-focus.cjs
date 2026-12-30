/** 🧭️ Checks Plan waypoint removal focus and abandoned drags in packaged browser workflows. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18843";
const cases = [["chromium", chromium, { channel: "chrome" }, 320], ["webkit", webkit, {}, 1440]];

(async () => {
  for (const [engine, type, options, width] of cases) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      const page = await browser.newPage({ viewport: { width, height: 900 }, hasTouch: width < 400, locale: "en-US" });
      await page.goto(`${origin}/#/playground/plan?p=city-car~1.5`, { waitUntil: "domcontentloaded" });
      await page.getByRole("button", { name: "Use the linked composition" }).click();
      const stage = page.locator('[data-viewpoint="plan"][data-metre-px]');
      const placement = stage.locator('[data-placement="url-0"]:visible').first();
      await placement.click();
      const add = page.getByRole("button", { name: "Add waypoint" });
      await add.click();
      await add.click();
      const points = stage.locator("[data-waypoint]");
      await points.nth(1).waitFor();
      const first = points.first();
      if (width > 1000) {
        const idle = await first.evaluate((button) => getComputedStyle(button).backgroundColor);
        await first.hover();
        assert.notEqual(await first.evaluate((button) => getComputedStyle(button).backgroundColor), idle);
      }
      await first.press("Shift+F10");
      await page.getByRole("menuitem", { name: "Remove waypoint" }).press("Enter");
      assert.equal(await points.count(), 1);
      await page.waitForFunction(() => document.activeElement?.matches('[data-waypoint="0"][aria-pressed="true"]'), undefined, { timeout: 5000 });
      const originalAddress = page.url();
      await first.scrollIntoViewIfNeeded();
      const box = await first.boundingBox();
      assert(box);
      const x = box.x + box.width / 2;
      const y = box.y + box.height / 2;
      const start = await first.evaluate((button) => button.style.left);
      await first.evaluate((button) => button.addEventListener("gotpointercapture", (event) => { button.dataset.capturedPointer = String(event.pointerId); }, { once: true }));
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(x + 24, y, { steps: 3 });
      assert.notEqual(await first.evaluate((button) => button.style.left), start);
      await first.evaluate((button) => button.releasePointerCapture(Number(button.dataset.capturedPointer)));
      await page.mouse.move(x + 30, y);
      await page.mouse.up();
      assert.equal(await first.evaluate((button) => button.style.left), start);
      assert.equal(page.url(), originalAddress);
      await first.press("Delete");
      assert.equal(await points.count(), 0);
      assert(await placement.evaluate((button) => button === document.activeElement));
      console.log(JSON.stringify({ engine, width, contextRemoval: "focused waypoint", finalRemoval: "focused placement", captureLoss: "discarded" }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
