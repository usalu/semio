const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const base = process.argv[2];
async function check(browser, width, height, language) {
  const page = await browser.newPage({ viewport: { width, height }, locale: "fr-FR", hasTouch: width < 768, reducedMotion: "reduce" });
  page.setDefaultTimeout(50000);
  try {
    await page.goto(base, {waitUntil:"domcontentloaded"});
    await page.getByRole("button", {name: language === "en" ? "English" : "Deutsch", exact: true}).click();
    await page.goto(new URL("#/humans/walking-commuter?view=thermal&t=0", base).href, {waitUntil:"domcontentloaded"});
    const rail = page.locator("[data-viewer] form:visible").first();
    const wind = rail.locator("[data-air-section=wind] button").first();
    await wind.focus();
    assert.equal(await wind.getAttribute("aria-expanded"), "false");
    await wind.press("Enter");
    assert.equal(await wind.getAttribute("aria-expanded"), "true");
    const region = await rail.evaluate(el => {
      el.scrollTop = 0;
      const stage = el.closest("[data-viewer]").querySelector("[data-stage]");
      const before = stage.getBoundingClientRect().top;
      el.scrollTop = el.scrollHeight;
      const after = stage.getBoundingClientRect().top;
      return { height: el.clientHeight, contentHeight: el.scrollHeight, scrolled: el.scrollTop, width: el.clientWidth, contentWidth: el.scrollWidth, stageShift: after - before, overflow: getComputedStyle(el).overflowY };
    });
    assert.ok(region.width >= region.contentWidth - 1, JSON.stringify(region));
    if (width >= 1024) {
      assert.equal(region.overflow, "auto");
      assert.ok(region.height <= height * .75 + 1);
      assert.ok(region.scrolled > 0);
      assert.equal(region.stageShift, 0);
    } else {
      assert.equal(region.scrolled, 0);
      assert.ok(region.height >= region.contentHeight - 1);
    }
    const marks = rail.locator("[data-air-section=marks] button").first();
    await marks.scrollIntoViewIfNeeded();
    await marks.focus();
    assert.equal(await marks.evaluate(el => el === document.activeElement), true);
    console.log(JSON.stringify({ viewport: [width, height], language, ...region }));
  } catch(error) {
    console.error(page.url(), (await page.locator("body").innerText()).slice(0,600));
    throw error;
  } finally { await page.close(); }
}
(async () => {
  const browser = await chromium.launch({channel: process.env.BROWSER_CHANNEL || "chrome", args:["--disable-crash-reporter", "--disable-crashpad"]});
  try {
    for (const view of [[1440,900,"en"],[320,640,"de"]]) await check(browser, ...view);
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });
