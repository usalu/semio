/** 🚴️ Verifies chronological clip insertion and focus on the new phase in real browsers. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18843";

(async () => {
  for (const [engine, type, options, width, locale] of [["chromium", chromium, { channel: "chrome" }, 320, "en-US"], ["webkit", webkit, {}, 1440, "de-DE"]]) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      const page = await browser.newPage({ viewport: { width, height: 900 }, hasTouch: width < 400, locale });
      const de = locale.startsWith("de");
      const clip = de ? "Animationsclip" : "Animation clip";
      const fraction = de ? "Phase ab Weganteil" : "Phase starts at path fraction";
      await page.goto(`${origin}/#/playground/plan?p=cyclist~2`, { waitUntil: "domcontentloaded" });
      await page.getByRole("button", { name: de ? "Verlinkte Komposition verwenden" : "Use the linked composition" }).click();
      const rider = page.locator('[data-placement="url-0"]:visible').first();
      await rider.click();
      await page.getByRole("button", { name: de ? "Wegpunkt hinzufügen" : "Add waypoint" }).click();
      const add = page.getByRole("button", { name: de ? "Clipphase hinzufügen" : "Add clip phase" });
      await add.press("Enter");
      const firstClip = page.getByLabel(`${clip} 1`, { exact: true });
      const secondClip = page.getByLabel(`${clip} 2`, { exact: true });
      await firstClip.selectOption("brake-and-stop");
      await add.press("Enter");
      await secondClip.waitFor();
      assert.equal(await firstClip.evaluate((field) => field === document.activeElement), true);
      assert.equal(await page.getByLabel(`${fraction} 1`, { exact: true }).inputValue(), "0.25");
      assert.equal(await page.getByLabel(`${fraction} 2`, { exact: true }).inputValue(), "0.5");
      assert.equal(await firstClip.inputValue(), "pedal-cycle");
      assert.equal(await secondClip.inputValue(), "brake-and-stop");
      await page.getByText(de ? /Clipphase bei 25\s*% des Weges hinzugefügt\./u : /Clip phase added at 25% of the path\./u).waitFor();
      await firstClip.selectOption("dismount");
      await page.reload({ waitUntil: "domcontentloaded" });
      await rider.click();
      assert.equal(await firstClip.inputValue(), "dismount");
      assert.equal(await secondClip.inputValue(), "brake-and-stop");
      console.log(JSON.stringify({ engine, width, locale, focusedStart: 0.25, editedClip: "dismount", preservedBrake: 0.5 }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
