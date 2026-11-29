const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({channel: "chrome"});
  try {
    for (const [width, height, language, phone] of [[1200, 680, "en", false], [390, 800, "de", true]]) {
      const page = await browser.newPage({viewport: {width, height}, isMobile: phone, hasTouch: phone});
      await page.addInitScript(lang => localStorage.setItem("semio.staffage.v1", JSON.stringify({version: 1, state: {preferences: {language: lang, motion: "reduced"}}})), language);
      await page.goto(process.argv[2] + "/#/playground", {waitUntil: "domcontentloaded"});
      const selector = page.locator('select[aria-label="' + (language === "en" ? "Representation" : "Darstellung") + '"]').first();
      await selector.waitFor({state: "attached"});
      await selector.evaluate(el => {for(let p = el.parentElement; p; p = p.parentElement) if(p.tagName === "DETAILS") p.open = true;});
      await selector.click();
      const metrics = await selector.evaluate(el => {
        const option = el.options[0].getBoundingClientRect();
        return {trigger: el.getBoundingClientRect().width, menu: option.width, menuLeft: option.x, menuRight: option.right, opened: el.matches(":open"), name: el.getAttribute("aria-label")};
      });
      console.log(width, metrics);
      assert(metrics.opened && metrics.trigger < 240 && metrics.menu > 0 && metrics.menu < 260);
      assert(metrics.menuLeft >= 0 && metrics.menuRight <= width);
      await page.keyboard.press("End");
      await page.keyboard.press("Enter");
      assert.equal(await selector.inputValue(), "moments");
      await page.goto(process.argv[2] + "/#/all", {waitUntil: "domcontentloaded"});
      const sort = page.getByRole("combobox", {name: language === "en" ? "Sort by" : "Sortieren nach"});
      if (phone) {
        await page.getByRole("button", {name: "Filter", exact: true}).tap();
        await sort.tap();
      } else {
        await sort.click();
      }
      const sorting = await sort.evaluate(el => {
        const first = el.options[0].getBoundingClientRect();
        const last = el.options[el.options.length - 1].getBoundingClientRect();
        return {
          opened: el.matches(":open"),
          trigger: el.getBoundingClientRect().width,
          menu: first.width,
          bounds: {left: first.left, right: first.right, top: first.top, bottom: last.bottom},
          options: Array.from(el.options, option => option.value),
        };
      });
      console.log(width, sorting);
      assert(sorting.opened && sorting.trigger < 150 && sorting.menu >= sorting.trigger - 2 && sorting.menu < 150);
      assert(sorting.bounds.left >= 0 && sorting.bounds.right <= width && sorting.bounds.top >= 0 && sorting.bounds.bottom <= height);
      assert.deepEqual(sorting.options, ["name", "height", "mass", "power", "category"]);
      if (phone) {
        await sort.getByRole("option", {name: "Kategorie"}).tap();
      } else {
        await page.keyboard.press("End");
        await page.keyboard.press("Enter");
      }
      assert.equal(await sort.inputValue(), "category");
      assert.match(new URL(page.url()).hash, /[?&]sort=category(?:&|$)/);
      await page.close();
    }
  } finally {
    await browser.close();
  }
})().catch(error => {console.error(error); process.exitCode = 1;});
