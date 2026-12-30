/** 🖱️ checks trusted mouse movement, capture loss and orbit in the packaged 3D editor. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18794";

(async () => {
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
      await page.goto(`${origin}/#/playground/plan?p=city-car~2`, { waitUntil: "domcontentloaded" });
      await page.getByRole("button", { name: "Use the linked composition" }).click();
      await page.locator('[data-placement="url-0"]:visible').first().click();
      await page.getByRole("button", { name: "Add waypoint", exact: true }).click();
      await page.getByRole("link", { name: "3D", exact: true }).click();
      const model = page.locator('[data-model-playground][data-state="ready"]');
      const waypoint = model.locator('[data-model-waypoint="0"]:visible').first();
      await waypoint.waitFor({ timeout: 90000 });
      const readPoint = () => Promise.all(["X", "Z"].map((axis) => page.getByLabel(`Waypoint 1 ${axis}`, { exact: true }).inputValue()));
      const center = async () => {
        await waypoint.scrollIntoViewIfNeeded();
        const bounds = await waypoint.boundingBox();
        assert(bounds);
        return [bounds.x + bounds.width / 2, bounds.y + bounds.height / 2];
      };
      const initial = await readPoint();
      let [x, y] = await center();
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(x + 24, y + 10, { steps: 4 });
      assert.deepEqual(await readPoint(), initial);
      await page.mouse.up();
      const committed = await readPoint();
      assert.notDeepEqual(committed, initial);
      await model.waitFor({ timeout: 90000 });
      [x, y] = await center();
      await waypoint.evaluate((button) => button.addEventListener("gotpointercapture", (event) => { button.dataset.capturedPointer = String(event.pointerId); }, { once: true }));
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(x + 30, y + 12, { steps: 4 });
      await waypoint.evaluate((button) => button.releasePointerCapture(Number(button.dataset.capturedPointer)));
      await page.mouse.move(x + 33, y + 12);
      await page.mouse.up();
      assert.deepEqual(await readPoint(), committed);
      const canvas = model.locator("[data-model-canvas]");
      const canvasBounds = await canvas.boundingBox();
      assert(canvasBounds);
      [x, y] = await center();
      await page.mouse.move(canvasBounds.x + 42, canvasBounds.y + 55);
      await page.mouse.down();
      await page.mouse.move(canvasBounds.x + 74, canvasBounds.y + 72, { steps: 5 });
      await page.mouse.up();
      const [orbitedX, orbitedY] = await center();
      assert(Math.hypot(orbitedX - x, orbitedY - y) > 1, "Orbit should reproject the authored handle");
      assert.deepEqual(await readPoint(), committed);
      console.log(JSON.stringify({ engine, committed, cancellation: "discarded", orbit: "reprojected" }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
