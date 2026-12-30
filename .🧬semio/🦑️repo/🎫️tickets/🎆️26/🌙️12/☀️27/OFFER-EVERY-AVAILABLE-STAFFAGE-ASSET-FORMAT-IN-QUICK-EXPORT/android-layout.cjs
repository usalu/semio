/** 📱️ Checks packaged routes through Chrome on an Android emulator. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const [debuggerUrl, origin] = process.argv.slice(2);
assert(debuggerUrl && origin, "Pass Chrome remote debugging and the staged Pages origin");

(async () => {
  const browser = await chromium.connectOverCDP(debuggerUrl);
  const routes = [
    ["#/", "main"],
    ["#/all", "main"],
    ["#/vegetation/agave", "main"],
    ["#/playground/plan", "[data-stage=plan]"],
    ["#/humans/walking-commuter?vp=model", '[data-model-stage][data-state="ready"]'],
  ];
  try {
    const context = browser.contexts()[0];
    const page = await context.newPage();
    try {
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      for (const [hash, selector] of routes) {
        await page.goto(new URL(hash, origin).href, { waitUntil: "domcontentloaded" });
        await page.locator(selector).first().waitFor({ timeout: 90000 });
        const layout = await page.evaluate(() => ({
          viewport: innerWidth,
          scroll: document.documentElement.scrollWidth,
          touch: navigator.maxTouchPoints,
          backend: document.querySelector("[data-model-stage]")?.getAttribute("data-backend"),
        }));
        assert(layout.viewport > 0 && layout.viewport < 768 && layout.scroll <= layout.viewport, `${hash} overflows: ${JSON.stringify(layout)}`);
        assert(layout.touch > 0);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ chrome: browser.version(), hash, ...layout }));
      }
    } finally { await page.close(); }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
