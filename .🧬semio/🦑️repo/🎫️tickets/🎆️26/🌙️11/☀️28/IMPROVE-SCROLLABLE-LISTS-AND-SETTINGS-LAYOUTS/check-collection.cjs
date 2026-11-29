const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({channel: "chrome"});
  try {
    const page = await browser.newPage({viewport: {width: 1024, height: 600}});
    await page.addInitScript(() => localStorage.setItem("semio.staffage.v1", JSON.stringify({version: 1, state: {preferences: {language: "de"}}})));
    await page.goto(process.argv[2] + "/#/collections/street-life", {waitUntil: "domcontentloaded"});
    const region = page.getByRole("region", {name: "Stadtleben", exact: true});
    await region.getByRole("listitem").last().waitFor();
    await region.focus();
    await page.keyboard.press("End");
    await page.waitForFunction(() => document.activeElement?.scrollTop > 0);
    const metrics = await region.evaluate(element => {
      const heading = element.closest("[data-page]").querySelector("h1");
      return { width: element.clientWidth, contentWidth: element.scrollWidth, offset: element.scrollTop, headingVisible: heading.getBoundingClientRect().bottom > 0, documentOffset: document.scrollingElement.scrollTop };
    });
    console.log(metrics);
    assert(metrics.headingVisible && metrics.width === metrics.contentWidth && metrics.documentOffset === 0);
  } finally {
    await browser.close();
  }
})().catch(error => {console.error(error); process.exitCode = 1;});
