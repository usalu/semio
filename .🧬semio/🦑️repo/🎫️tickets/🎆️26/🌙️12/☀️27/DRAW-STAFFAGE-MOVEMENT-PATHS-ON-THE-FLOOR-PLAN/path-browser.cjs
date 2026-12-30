/** 🧭️ Exercises live floor-plan drawing through the mouse, touchscreen and keyboard. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  assert(origin);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    for (const [width, height, touch] of [[390, 844, true], [1440, 900, false]]) {
      const context = await browser.newContext({ viewport: { width, height }, hasTouch: touch, locale: "en-US" });
      try {
        const page = await context.newPage();
        const errors = [];
        page.on("pageerror", error => errors.push(error.message));
        await page.goto(new URL("#/playground/plan", origin).href);
        await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
        await page.getByRole("button", { name: /^City Car\b/i }).first().click();
        const stage = page.locator('[data-stage="plan"]');
        const path = () => page.evaluate(() => JSON.parse(localStorage.getItem("semio.staffage.v1")).state.playground.placements[0]);
        const saved = count => page.waitForFunction(length => JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground.placements[0]?.path?.length === length, count);
        const draw = stage.getByRole("button", { name: "Draw path", exact: true });
        await draw.click();
        const target = stage.getByRole("button", { name: "Add route waypoint on the plan" });
        await target.waitFor();
        const bounds = await target.boundingBox();
        const clip = await stage.boundingBox();
        const x = Math.min(clip.x + clip.width - 30, bounds.x + bounds.width * 0.6);
        const y = Math.min(clip.y + clip.height - 30, bounds.y + bounds.height * 0.68);
        if (touch) await page.touchscreen.tap(x, y); else await page.mouse.click(x, y);
        await stage.getByRole("button", { name: "Waypoint 1", exact: true }).waitFor();
        await saved(1);
        const first = await path();
        assert(first.autoTiming);
        assert.equal(first.pick.clip, "drive-by");
        assert(Math.abs(first.speedMS - 5) < 0.001);
        await target.press("Shift+ArrowLeft");
        await target.press("Shift+ArrowUp");
        await target.press("Enter");
        await stage.getByRole("button", { name: "Waypoint 2", exact: true }).waitFor();
        await saved(2);
        const second = await path();
        assert(Math.abs(second.path[1].xM - Math.max(0, first.path[0].xM - 1)) < 0.001);
        assert(Math.abs(second.path[1].zM - (first.path[0].zM + 1)) < 0.001);
        assert((await stage.locator("polyline").first().getAttribute("points")).split(" ").length > 100);
        await target.press("Escape");
        assert(await draw.evaluate(button => button === document.activeElement));
        assert.equal(await target.count(), 0);
        await page.getByRole("button", { name: "Undo", exact: true }).click();
        await saved(1);
        assert.deepEqual((await path()).path, first.path);
        await page.reload();
        await stage.getByRole("button", { name: /^City Car\b/i }).first().click();
        await stage.getByRole("button", { name: "Waypoint 1", exact: true }).waitFor();
        await stage.getByRole("button", { name: "Placement actions", exact: true }).click();
        await page.getByRole("menuitem", { name: "Draw path", exact: true }).click();
        assert(await target.evaluate(element => element === document.activeElement));
        await target.press("Escape");
        if (touch && engine === "chromium") {
          const bar = page.locator("[data-timeline] [data-bar]").first();
          await bar.scrollIntoViewIfNeeded();
          const start = await bar.evaluate(element => {
            const box = element.getBoundingClientRect();
            const y = box.top + box.height / 2;
            for (let x = box.left + 1; x < box.right; x += 2) {
              if (element === document.elementFromPoint(x, y)) return { x, y };
            }
            throw new Error(`Timeline start handle has no hit target: ${JSON.stringify(box)} hit ${document.elementFromPoint(box.left + 3, y)?.outerHTML.slice(0, 360)}`);
          });
          const before = await path();
          const input = await context.newCDPSession(page);
          await input.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [start] });
          await input.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: start.x + 32, y: start.y }] });
          await page.waitForFunction(value => document.querySelector("[data-timeline] [data-bar]").getAttribute("data-start-s") !== String(value), before.startS, { timeout: 5000 });
          await input.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
          await page.waitForFunction(value => document.querySelector("[data-timeline] [data-bar]").getAttribute("data-start-s") === String(value), before.startS);
          assert.equal((await path()).startS, before.startS);
          await page.getByRole("checkbox", { name: /print size/i }).check();
          await draw.click();
          const viewport = stage.locator("[data-staffage-scroll]");
          const plan = await viewport.boundingBox();
          const pan = { x: plan.x + plan.width * 0.7, y: plan.y + plan.height * 0.55 };
          const scrollBefore = await viewport.evaluate(element => element.scrollLeft);
          await input.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [pan] });
          for (const distance of [25, 50, 75]) await input.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: pan.x - distance, y: pan.y }] });
          await input.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
          await page.waitForFunction(value => document.querySelector('[data-stage="plan"] [data-staffage-scroll]').scrollLeft > value, scrollBefore, { timeout: 5000 });
          assert.deepEqual((await path()).path, first.path);
        }
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, width, touch, speed: first.speedMS, first: first.path[0], second: second.path[1] }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
