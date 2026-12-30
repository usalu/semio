/** 🖥️ Checks exact packaged layouts in portrait, landscape and desktop Chrome and WebKit. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18843";
const shapes = [[320, 560], [568, 320], [768, 1024], [1024, 768], [1440, 900]];
const routes = [
  ["#/", "main"],
  ["#/all", "main"],
  ["#/vegetation/agave", '[data-staffage-figure][data-asset="agave"]'],
  ["#/playground/plan", "[data-stage=plan]"],
  ["#/humans/walking-commuter?vp=model", '[data-model-stage][data-state="ready"]'],
];

(async () => {
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      for (const [width, height] of shapes) {
        const mobile = width !== 1440;
        const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: mobile ? 2 : 1, hasTouch: mobile, isMobile: mobile, locale: height < width ? "de-DE" : "en-US" });
        try {
          const errors = [];
          page.on("pageerror", (error) => errors.push(error.message));
          for (const [hash, selector] of routes) {
            await page.goto(new URL(hash, origin).href, { waitUntil: "domcontentloaded" });
            await page.locator(selector).first().waitFor({ timeout: 60000 });
            const layout = await page.evaluate(() => ({
              width: innerWidth,
              scroll: document.documentElement.scrollWidth,
              backend: document.querySelector("[data-model-stage]")?.getAttribute("data-backend"),
            }));
            assert.equal(layout.width, width, `${engine} ${hash} viewport differs from ${width}`);
            assert(layout.scroll <= width, `${engine} ${hash} horizontal overflow ${layout.scroll} > ${width}`);
            assert.deepEqual(errors, []);
            console.log(JSON.stringify({ engine, width, height, hash, ...layout }));
          }
        } finally { await page.context().close(); }
      }
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
