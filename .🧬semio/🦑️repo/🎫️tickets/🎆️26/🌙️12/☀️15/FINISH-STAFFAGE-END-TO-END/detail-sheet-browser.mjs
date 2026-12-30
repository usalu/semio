/** 📐️ Compares complete aligned sheets and synchronized clip frames in Chrome. */
import assert from "node:assert/strict";
import { chromium } from "playwright";

const [baseline, candidate] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome" });
const cell = "[data-three-views] [data-staffage-figure]";
const route = "/#/humans/person-pushing-bicycle?vp=front&vl=all&view=dark-line&scale=50";
const poses = ["walk-heel-strike-l", "parking-raises-wheel"];
const clip = "&clip=park-on-stand";
const errors = [];
const addressAt = (time) => `${route}${clip}&t=${time}`;

async function open(origin, address) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
  page.on("pageerror", (error) => errors.push(error.message));
  await page.addInitScript(() => {
    globalThis.sheetTasks = [];
    new PerformanceObserver((list) => globalThis.sheetTasks.push(...list.getEntries().map(({ startTime, duration }) => ({ startTime, duration })))).observe({ type: "longtask", buffered: true });
  });
  await page.goto(origin + address, { timeout: 120_000 });
  await waitForSheet(page);
  return page;
}

function waitForSheet(page, at) {
  return page.waitForFunction(({ cell, at }) => {
    const figures = [...document.querySelectorAll(cell)];
    return figures.length === 3 && figures.every((figure) => figure.querySelector("svg") !== null && (at === undefined || Math.abs(Number(figure.getAttribute("data-time")) - at) < 1e-6));
  }, { cell, at }, { timeout: 120_000 });
}

function snapshot(page) {
  return page.locator(cell).evaluateAll((figures) => figures.map((figure) => ({
    viewpoint: figure.dataset.viewpoint,
    time: figure.dataset.time,
    width: figure.dataset.widthMm,
    height: figure.dataset.heightMm,
    svg: figure.querySelector("svg").outerHTML,
  })));
}

try {
  const expectedPose = await open(baseline, `${route}&pose=${poses[1]}`);
  const expected = await snapshot(expectedPose);
  await expectedPose.close();
  const actual = await open(candidate, `${route}&pose=${poses[0]}`);
  const before = await snapshot(actual);
  assert.notDeepEqual(before, expected);
  const started = await actual.evaluate((pose) => {
    const start = performance.now();
    document.querySelector(`[data-card="${pose}"]`).click();
    return start;
  }, poses[1]);
  await actual.waitForFunction(({ cell, expected }) => {
    const figures = [...document.querySelectorAll(cell)];
    return figures.length === expected.length && figures.every((figure, i) => figure.querySelector("svg")?.outerHTML === expected[i].svg);
  }, { cell, expected }, { timeout: 120_000 });
  assert.deepEqual(await snapshot(actual), expected);
  await actual.locator('[data-three-views] figure[data-viewpoint="plan"] button').click();
  assert.equal(await actual.locator("[data-three-views] figure[data-focus]").getAttribute("data-viewpoint"), "plan");
  assert.deepEqual(await snapshot(actual), expected);
  const timings = await actual.evaluate((started) => ({
    longestTaskMs: Math.max(0, ...globalThis.sheetTasks.filter(({ startTime }) => startTime >= started).map(({ duration }) => Math.round(duration))),
  }), started);
  console.log({ pose: poses[1], identicalFigures: expected.length, ...timings });
  await actual.close();

  const originalClip = await open(baseline, addressAt(0));
  const batchedClip = await open(candidate, addressAt(0));
  for (const time of [0, 1, 2.4]) {
    await Promise.all([originalClip, batchedClip].map(async (page) => {
      await page.getByRole("slider", { name: "Time", exact: true }).fill(String(time));
      await waitForSheet(page, time);
    }));
    assert.deepEqual(await snapshot(batchedClip), await snapshot(originalClip));
    console.log({ clip: "park-on-stand", time, identicalFigures: 3 });
  }
  await batchedClip.evaluate((hash) => { location.hash = hash; }, addressAt(1).slice(1));
  await waitForSheet(batchedClip, 1);
  await batchedClip.getByRole("button", { name: "Play", exact: true }).click();
  await batchedClip.waitForFunction((cell) => Array.from(document.querySelectorAll(cell)).some((figure) => figure.getAttribute("data-time") !== "1"), cell, { timeout: 10_000 });
  const times = await batchedClip.evaluate(async (cell) => {
    const groups = [];
    for (let frame = 0; frame < 20; frame++) {
      await new Promise(resolve => requestAnimationFrame(resolve));
      groups.push(Array.from(document.querySelectorAll(cell), (figure) => figure.getAttribute("data-time")));
    }
    return groups;
  }, cell);
  assert(times.every((group) => group.length === 3 && new Set(group).size === 1), "Each painted sheet contains one moment");
  console.log({ livePlaybackSamples: times.length, synchronized: true });
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
