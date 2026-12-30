/** 📋️ Verifies timeline actions through the real keyboard, mouse and touchscreen controls. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

async function check(browser, base, width) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, locale: "en-US", hasTouch: width < 600, isMobile: width < 600, reducedMotion: "reduce" });
  try {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", base).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
    await page.getByRole("button", { name: /^City Car\b/i }).first().click();
    await page.getByRole("button", { name: "Add waypoint", exact: true }).click();
    const actor = page.locator('[data-stage="plan"] button[data-placement]:visible').first();
    const initialX = Number(await actor.getAttribute("data-x-m"));
    const waypoint = page.getByLabel("Waypoint 1 X", { exact: true });
    await waypoint.fill((initialX + 8).toFixed(2));
    await waypoint.press("Tab");
    const timeline = page.locator("[data-timeline]:visible");
    const withWait = process.env.STAFFAGE_VERIFY_WAIT === "true";
    const wait = timeline.locator('[data-dwell-window="0"]').first();
    if (withWait) {
      const inspector = page.locator("[data-asset-panel]");
      await inspector.getByRole("button", { name: "Add wait action", exact: true }).click();
      await inspector.getByLabel("Wait action 1", { exact: true }).selectOption("park-and-open-hatch");
      await wait.click();
      const stopped = Number(await actor.getAttribute("data-x-m"));
      assert(Math.abs(stopped - initialX - 4) < 0.02);
      const scrub = inspector.getByRole("slider", { name: "Clip time" });
      assert(Number(await scrub.inputValue()) < 0.04);
      await timeline.getByRole("button", { name: "Play", exact: true }).press("Shift+ArrowRight");
      assert(Number(await scrub.inputValue()) > 0.25);
      assert(Math.abs(Number(await actor.getAttribute("data-x-m")) - stopped) < 0.02);
    }
    const rows = timeline.locator("[data-timeline-row]");
    const track = rows.first().locator("[data-bar]");
    const menu = page.getByRole("menu", { name: "Timeline actions for City Car" });
    const start = await track.getAttribute("data-start-s");
    const end = Number(await track.getAttribute("data-end-s"));
    assert(end > 1, `Expected a track that defines the end of the scene, got ${end}`);
    await track.focus();
    await track.press("Shift+F10");
    await menu.waitFor();
    assert(await menu.getByRole("menuitem", { name: "Seek to track start", exact: true }).evaluate(button => button === document.activeElement));
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    assert(await track.evaluate(element => element === document.activeElement));
    const trigger = rows.first().getByRole("button", { name: "Timeline actions for City Car" });
    await trigger.scrollIntoViewIfNeeded();
    const bounds = await trigger.boundingBox();
    assert(bounds && bounds.width >= 44 && bounds.height >= 44);
    if (width < 600) await page.touchscreen.tap(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
    else await trigger.click();
    await menu.getByRole("menuitem", { name: "Seek to track end", exact: true }).click();
    const timer = timeline.locator('input[type="range"]').first();
    const spoken = await timer.getAttribute("aria-valuetext");
    const clock = Number(/^([\d.]+)/u.exec(spoken ?? "")?.[1]);
    const value = Number(await timer.inputValue()), max = Number(await timer.getAttribute("max"));
    assert(Math.abs(clock - end) < 0.035, JSON.stringify({ width, end, clock, spoken, value, endNow: await track.getAttribute("data-end-s"), max }));
    assert(Math.abs(value - max) < 1e-8, JSON.stringify({ width, value, max }));
    assert.equal(await track.getAttribute("data-start-s"), start);
    await (withWait ? wait : track).click({ button: "right" });
    await menu.getByRole("menuitem", { name: "Duplicate", exact: true }).click();
    await rows.nth(1).waitFor();
    const copied = rows.nth(1).getByRole("button", { name: "Timeline actions for City Car" });
    assert(await copied.evaluate(button => button === document.activeElement));
    await copied.press("ContextMenu");
    await menu.getByRole("menuitem", { name: "Remove", exact: true }).click();
    await rows.nth(1).waitFor({ state: "detached" });
    assert(await trigger.evaluate(button => button === document.activeElement));
    assert.equal(await track.getAttribute("data-start-s"), start);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ width, clock, targetWidth: bounds.width, targetHeight: bounds.height, waitVerified: withWait }));
  } finally { await context.close(); }
}

(async () => {
  const [base, engine = "chromium"] = process.argv.slice(2);
  assert(base);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    for (const width of [390, 1440]) await check(browser, base, width);
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
