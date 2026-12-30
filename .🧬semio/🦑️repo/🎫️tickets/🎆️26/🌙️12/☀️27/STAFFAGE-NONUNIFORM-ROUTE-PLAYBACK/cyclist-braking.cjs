/** 🚴️ Exercises an authored Cyclist braking phase through the released inspector. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18842";
const fallback = /use a constant travel speed because the clips cannot cover/i;

(async () => {
  for (const [engine, type, options, width] of [["chromium", chromium, { channel: "chrome" }, 390], ["webkit", webkit, {}, 1440]]) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      const page = await browser.newPage({ viewport: { width, height: 900 }, hasTouch: width < 400, locale: "en-US" });
      await page.goto(`${origin}/#/playground/plan?p=cyclist~2`, { waitUntil: "domcontentloaded" });
      await page.getByRole("button", { name: "Use the linked composition" }).click();
      const rider = page.locator('[data-placement="url-0"]:visible').first();
      await rider.click();
      await page.getByRole("button", { name: "Add waypoint" }).click();
      const end = page.getByRole("textbox", { name: "Waypoint 1 X", exact: true });
      await end.fill("9.69");
      await end.blur();
      await page.getByRole("button", { name: "Add clip phase" }).click();
      await page.getByLabel("Animation clip 1", { exact: true }).selectOption("brake-and-stop");
      assert.equal(await page.getByLabel("Phase starts at path fraction 1", { exact: true }).inputValue(), "0.5");
      assert.equal(await page.getByLabel("Animation clip 1", { exact: true }).inputValue(), "brake-and-stop");
      assert.equal(await page.getByText(fallback).count(), 0);
      console.log(JSON.stringify({ engine, width, brakingFrom: 0.5, trackEnd: await end.inputValue(), fallback: false }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
