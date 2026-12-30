/** 🚦️ Checks mixed vehicle travel, fallback controls and its parked action in the real playground. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { chromium, webkit } = require("playwright");

const placement = () => JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground.placements[0];
const near = (a, b) => assert(Math.abs(a - b) < 0.02, `${a} differs from ${b}`);

async function check(browser, base, width) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, locale: "en-US", hasTouch: width < 600, reducedMotion: "reduce", acceptDownloads: true });
  try {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", base).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
    await page.getByRole("button", { name: /^City Car\b/i }).first().click();
    const inspector = page.locator("[data-asset-panel]");
    await inspector.getByRole("button", { name: "Add waypoint", exact: true }).click();
    await inspector.getByRole("button", { name: "Add clip phase", exact: true }).click();
    await inspector.getByLabel("Animation clip 1", { exact: true }).selectOption("park-and-open-hatch");
    await inspector.getByRole("checkbox", { name: "Loop", exact: true }).uncheck();
    const start = (await page.evaluate(placement)).xM;
    const waypoint = inspector.getByLabel("Waypoint 1 X", { exact: true });
    const timeline = page.locator("[data-timeline]");
    const time = timeline.locator('input[type="range"]').first();
    const vehicle = page.locator('[data-stage="plan"] button[data-placement]:visible').first();
    const x = async () => Number(await vehicle.getAttribute("data-x-m"));
    const fallback = inspector.getByText(/^Phases starting at 50% of the route use a constant travel speed/u);
    await waypoint.fill((start + 18).toFixed(2));
    await waypoint.press("Tab");
    await fallback.waitFor();
    const transport = timeline.getByRole("button", { name: "Play", exact: true });
    await transport.press("Home");
    await transport.press("Shift+ArrowRight");
    await transport.press("ArrowRight");
    await transport.press("ArrowRight");
    near(Number(await time.inputValue()), 0.4);
    near(await x(), start);
    for (let step = 0; step < 3; step++) await transport.press("Shift+ArrowRight");
    near(Number(await time.inputValue()), 1.4);
    assert(await x() > start + 0.05, JSON.stringify(await page.evaluate(() => ({
      placement: JSON.parse(localStorage.getItem("semio.staffage.v1"))?.state.playground.placements[0],
      x: [...document.querySelectorAll('[data-stage="plan"] button[data-placement]')].map(button => [button.dataset.xM, button.dataset.selected, button.getBoundingClientRect().width]),
      phase: document.querySelector("[data-timeline-row]")?.dataset.phase,
    }))));
    await waypoint.fill((start + 12).toFixed(2));
    await waypoint.press("Tab");
    await fallback.waitFor({ state: "detached" });
    await time.press("End");
    near(await x(), start + 12);
    const clipTime = Number(await inspector.getByRole("slider", { name: "Clip time" }).inputValue());
    assert(clipTime > 8.5, `The parked tailgate clip stopped at ${clipTime} s`);
    const lastWaypointX = await x();
    let tailgateDegrees;
    if (width === 390) {
      await page.getByRole("link", { name: "3D", exact: true }).click();
      const model = page.locator('[data-model-playground][data-state="ready"]');
      await model.waitFor({ timeout: 90000 });
      await model.getByRole("button", { name: "Quick export formats" }).click();
      const [file] = await Promise.all([page.waitForEvent("download", { timeout: 60000 }), page.getByRole("menuitem", { name: "JSON", exact: true }).click()]);
      const document = JSON.parse(readFileSync(await file.path(), "utf8"));
      const track = document.animations[0]?.tracks.find(({ target }) => target?.node === "p0-hatch" && target.path === "rotation");
      assert(track?.values.length >= 8, "The composed tailgate animation must have a rotation track");
      const first = track.values.slice(0, 4), last = track.values.slice(-4);
      const dot = first.reduce((sum, component, index) => sum + component * last[index], 0);
      tailgateDegrees = Math.acos(Math.min(1, Math.abs(dot))) * 360 / Math.PI;
      near(tailgateDegrees, 100);
    }
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ width, idleX: start, lastWaypointX, clipTime, tailgateDegrees }));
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
