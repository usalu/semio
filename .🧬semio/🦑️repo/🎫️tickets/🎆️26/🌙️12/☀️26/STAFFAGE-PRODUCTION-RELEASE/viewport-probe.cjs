/** 📱️ Checks the static archive at desktop, tablet and phone viewport sizes. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const viewports = [
  { width: 1440, height: 900, touch: false },
  { width: 834, height: 1112, touch: true },
  { width: 375, height: 667, touch: true },
  { width: 667, height: 375, touch: true },
];

async function check(browser, base, { touch, ...viewport }) {
  const context = await browser.newContext({ viewport, locale: "en-US", hasTouch: touch, isMobile: touch });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  try {
    const response = await page.goto(`${base}#/playground`, { waitUntil: "domcontentloaded" });
    assert.equal(response.status(), 200);
    await page.getByRole("searchbox", { name: "Search assets" }).waitFor({ timeout: 15000 });
    const metrics = await page.evaluate(() => ({
      width: innerWidth,
      scrollWidth: document.documentElement.scrollWidth,
      domContentLoadedMs: Math.round(performance.getEntriesByType("navigation")[0].domContentLoadedEventEnd),
    }));
    assert(metrics.scrollWidth <= metrics.width + 1, JSON.stringify(metrics));
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ viewport, touch, ...metrics }));
  } finally {
    await context.close();
  }
}

(async () => {
  assert(process.argv[2], "Usage: node viewport-probe.cjs URL");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    for (const viewport of viewports) await check(browser, process.argv[2], viewport);
  } finally {
    await browser.close();
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
