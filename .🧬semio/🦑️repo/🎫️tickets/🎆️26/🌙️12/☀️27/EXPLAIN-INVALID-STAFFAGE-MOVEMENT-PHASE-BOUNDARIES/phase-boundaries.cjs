/** 🧭️ Exercises phase boundaries from editing through persistence in two browser engines. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18843";
const cases = [
  ["chromium", chromium, { channel: "chrome" }, 320, "en-US", "Phase starts at path fraction", "Use the linked composition", "Add waypoint", "Add clip phase", /another phase/iu],
  ["webkit", webkit, {}, 1440, "de-DE", "Phase ab Weganteil", "Verlinkte Komposition verwenden", "Wegpunkt hinzufügen", "Clipphase hinzufügen", /andere Phase/iu],
];

(async () => {
  for (const [engine, type, options, width, locale, field, useLink, waypoint, phase, duplicate] of cases) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      const page = await browser.newPage({ viewport: { width, height: 900 }, hasTouch: width < 400, locale });
      await page.goto(`${origin}/#/playground?p=city-car~1.5`, { waitUntil: "domcontentloaded" });
      await page.getByRole("button", { name: useLink }).click();
      const placement = page.locator('[data-placement="url-0"]:visible').first();
      await placement.click();
      await page.getByRole("button", { name: waypoint }).click();
      await page.getByRole("button", { name: phase }).click();
      await page.getByRole("button", { name: phase }).click();
      const firstField = page.getByLabel(`${field} 1`, { exact: true });
      const secondField = page.getByLabel(`${field} 2`, { exact: true });
      await secondField.waitFor();
      const values = await Promise.all([firstField.inputValue(), secondField.inputValue()]);
      assert.deepEqual([...values].sort(), ["0.25", "0.5"]);
      const later = values[0] === "0.5" ? firstField : secondField;
      const validAddress = page.url();
      await later.fill("0.25");
      assert.equal(await later.getAttribute("aria-invalid"), "true");
      assert.match(await later.evaluate((input) => document.getElementById(input.getAttribute("aria-describedby"))?.textContent ?? ""), duplicate);
      await later.blur();
      assert.equal(await later.inputValue(), "0.25");
      assert.equal(page.url(), validAddress);
      await later.fill("1");
      assert.equal(await later.getAttribute("aria-invalid"), "true");
      assert.match(await later.evaluate((input) => document.getElementById(input.getAttribute("aria-describedby"))?.textContent ?? ""), /0[.,]01.*0[.,]99/u);
      await later.press("Escape");
      assert.equal(await later.getAttribute("aria-invalid"), null);
      assert.equal(await later.inputValue(), "0.5");
      await later.fill("0.75");
      assert.equal(await later.getAttribute("aria-invalid"), null);
      await later.blur();
      await page.reload({ waitUntil: "domcontentloaded" });
      await placement.click();
      assert.equal(await secondField.inputValue(), "0.75");
      console.log(JSON.stringify({ engine, width, locale, duplicate: "explained", range: "explained", correctedBoundary: "0.75" }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
