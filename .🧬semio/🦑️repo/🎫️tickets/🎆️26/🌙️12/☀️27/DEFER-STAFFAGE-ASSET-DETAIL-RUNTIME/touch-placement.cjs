/** 👆️ Moves an actual plan placement through Chromium's native touch event pipeline. */
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const [origin] = process.argv.slice(2);
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", hasTouch: true, reducedMotion: "reduce" });
    await page.goto(new URL("#/playground/plan", origin).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("Walking Commuter");
    await page.getByRole("button", { name: /^Walking Commuter/ }).first().tap();
    const actor = page.locator('[data-stage="plan"] button[data-placement]').first();
    await actor.scrollIntoViewIfNeeded();
    const box = await actor.boundingBox();
    const before = await actor.evaluate(target => ({ x: Number(target.dataset.xM), z: Number(target.dataset.zM) }));
    const session = await page.context().newCDPSession(page);
    const x = box.x + box.width / 2;
    const y = box.y + box.height / 2;
    await session.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
    await session.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + 24, y: y - 16 }] });
    await session.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await page.waitForFunction(({ prior }) => {
      const target = document.querySelector('[data-stage="plan"] button[data-placement]');
      return Number(target?.dataset.xM) > prior.x && Number(target?.dataset.zM) > prior.z;
    }, { prior: before });
    const after = await actor.evaluate(target => ({ x: Number(target.dataset.xM), z: Number(target.dataset.zM) }));
    assert(after.x > before.x && after.z > before.z);
    console.log(JSON.stringify({ before, after }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
