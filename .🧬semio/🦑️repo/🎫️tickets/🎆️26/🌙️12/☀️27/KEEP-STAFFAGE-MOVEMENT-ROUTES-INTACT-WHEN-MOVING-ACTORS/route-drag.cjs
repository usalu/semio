/** 🧭️ Exercises live whole-route drag preview, persistence and undo in the built site. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const readPlacement = () => JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground.placements[0];
const near = (a, b) => assert(Math.abs(a - b) < 0.001, `${a} differs from ${b}`);

async function verify(browser, origin, width, height, touch) {
  const context = await browser.newContext({ viewport: { width, height }, hasTouch: touch, locale: "en-US", reducedMotion: "reduce" });
  try {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", origin).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
    await page.getByRole("button", { name: /^City Car\b/i }).first().click();
    const stage = page.locator('[data-stage="plan"]');
    await stage.getByRole("button", { name: "Draw path", exact: true }).click();
    const ground = stage.getByRole("button", { name: "Add route waypoint on the plan" });
    for (const key of ["Shift+ArrowRight", "Shift+ArrowUp", "Enter", "Shift+ArrowRight", "Enter", "Escape"]) await ground.press(key);
    const lastWaypoint = stage.getByRole("button", { name: "Waypoint 2", exact: true });
    await lastWaypoint.waitFor();
    const before = await page.evaluate(readPlacement);
    const figure = stage.locator("button[data-placement]").first();
    await figure.scrollIntoViewIfNeeded();
    const actor = await figure.boundingBox();
    const metrePx = Number(await stage.locator("[data-metre-px]").getAttribute("data-metre-px"));
    const x = actor.x + actor.width / 2;
    const y = actor.y + actor.height / 2;
    const target = { x: x + metrePx * 0.65, y: y + metrePx * 0.25 };
    const cdp = touch ? await context.newCDPSession(page) : null;
    if (cdp) {
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [target] });
    } else {
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(target.x, target.y, { steps: 4 });
    }
    const route = stage.locator("polyline[transform]").first();
    await route.waitFor({ timeout: 5000 });
    const transform = await route.getAttribute("transform");
    const preview = transform.slice("translate(".length, -1).split(" ").map(Number);
    assert.deepEqual((await page.evaluate(readPlacement)).path, before.path);
    if (cdp) await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    else await page.mouse.up();
    await route.waitFor({ state: "detached" });
    await page.waitForFunction(value => JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground.placements[0]?.xM !== value, before.xM);
    const after = await page.evaluate(readPlacement);
    const dx = after.xM - before.xM;
    const dz = after.zM - before.zM;
    assert(dx > 0.1);
    near(dx, preview[0] / metrePx);
    near(dz, -preview[1] / metrePx);
    after.path.forEach((point, index) => {
      near(point.xM - before.path[index].xM, dx);
      near(point.zM - before.path[index].zM, dz);
    });
    assert.equal(after.speedMS, before.speedMS);
    assert.equal(after.autoTiming, before.autoTiming);
    await page.getByRole("button", { name: "Undo", exact: true }).click();
    await page.waitForFunction(value => JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground.placements[0]?.xM === value, before.xM);
    assert.deepEqual((await page.evaluate(readPlacement)).path, before.path);
    const timeline = page.locator("[data-timeline]");
    const scrub = timeline.locator('input[type="range"]').first();
    const actorX = async () => Number(await figure.getAttribute("data-x-m"));
    await scrub.fill("0.4");
    near(await actorX(), before.xM);
    await scrub.fill("1.2");
    await page.waitForFunction(value => Number(document.querySelector('[data-stage="plan"] button[data-placement]')?.getAttribute("data-x-m")) > value + 0.05, before.xM);
    const driven = await actorX();
    await timeline.getByRole("button", { name: "Pause City Car", exact: true }).click();
    await scrub.fill("0");
    near(await actorX(), driven);
    const held = await page.evaluate(readPlacement);
    assert(held.holdRouteS > 1);
    await timeline.getByRole("button", { name: "Play City Car", exact: true }).click();
    near(await actorX(), before.xM);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ width, touch, dx, dz, waypoints: after.path.length, idleX: before.xM, drivenX: driven, holdRouteS: held.holdRouteS }));
  } finally { await context.close(); }
}

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  assert(origin);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    await verify(browser, origin, 1440, 900, false);
    if (engine === "chromium") await verify(browser, origin, 390, 844, true);
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
