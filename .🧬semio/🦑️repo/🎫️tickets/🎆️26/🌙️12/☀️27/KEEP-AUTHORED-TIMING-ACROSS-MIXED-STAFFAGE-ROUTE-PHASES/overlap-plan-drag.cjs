/** 👆️ Checks trusted Chromium touch selection and capture across overlapping plan placements. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const [base] = process.argv.slice(2);
  assert(base);
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    for (const viewport of [{ width: 390, height: 844 }, { width: 768, height: 1024 }]) {
      const context = await browser.newContext({ viewport, hasTouch: true, isMobile: true, locale: "en-US", reducedMotion: "reduce" });
      try {
        const page = await context.newPage();
        await page.goto(new URL("#/playground/plan?p=walking-commuter~1.5&p=cyclist~1.5", base).href);
        await page.getByRole("button", { name: "Use the linked composition" }).click();
        const stage = page.locator('[data-stage="plan"]');
        const walker = stage.locator('[data-placement="url-0"]:visible').first();
        const cyclist = stage.locator('[data-placement="url-1"]:visible').first();
        await walker.waitFor();
        await cyclist.waitFor();
        await walker.scrollIntoViewIfNeeded();
        const box = async (target) => {
          const bounds = await target.boundingBox();
          return { ...bounds, hitWidth: Number(await target.getAttribute("data-hit-width")), hitHeight: Number(await target.getAttribute("data-hit-height")) };
        };
        const a = await box(walker), b = await box(cyclist);
        const left = Math.max(a.x, b.x), right = Math.min(a.x + a.hitWidth, b.x + b.hitWidth);
        const top = Math.max(a.y, b.y), bottom = Math.min(a.y + a.hitHeight, b.y + b.hitHeight);
        assert(right > left && bottom > top);
        const origin = { x: (left + right) / 2, y: (top + bottom) / 2 };
        await page.touchscreen.tap(origin.x, origin.y);
        const menu = page.getByRole("menu", { name: "Choose a placement" });
        await menu.getByRole("menuitem", { name: /Walking Commuter/u }).click();
        assert.equal(await walker.getAttribute("aria-pressed"), "true");
        const before = Number(await walker.getAttribute("data-x-m"));
        const other = Number(await cyclist.getAttribute("data-x-m"));
        await page.evaluate(() => {
          window.overlapTrustedDrag = false;
          document.addEventListener("pointermove", (event) => {
            if (event.isTrusted && event.pointerType === "touch") window.overlapTrustedDrag = true;
          }, { capture: true });
        });
        const input = await context.newCDPSession(page);
        await input.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [origin] });
        for (const dx of [6, 12, 20]) await input.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: origin.x + dx, y: origin.y }] });
        await input.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
        await page.waitForFunction(value => {
          const state = JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground;
          return state?.placements.find(placement => placement.id === "url-0")?.xM > value;
        }, before);
        const after = Number(await walker.getAttribute("data-x-m"));
        assert(await page.evaluate(() => window.overlapTrustedDrag));
        assert(after > before);
        assert.equal(Number(await cyclist.getAttribute("data-x-m")), other);
        assert.equal(await menu.count(), 0);
        console.log(JSON.stringify({ width: viewport.width, before, after, other, trustedTouchDrag: true }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
