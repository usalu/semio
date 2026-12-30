/** 🔬 Compare accessible analysis, model results, and paused clip drawings across two releases. */
import assert from "node:assert/strict";
import { chromium } from "playwright";

const [baseline = "http://127.0.0.1:18765", candidate = "http://127.0.0.1:18771"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", headless: true });
const errors = [];
const figure = '[data-stage] [data-staffage-figure][data-fit="paper"][data-asset="person-pushing-bicycle"][data-viewpoint="front"]';
async function pageAt(origin, query) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
  page.setDefaultTimeout(90000);
  page.on("pageerror", error => errors.push(`${origin}: ${error.message}`));
  await page.goto(`${origin}/#/humans/person-pushing-bicycle?vp=front&scale=50&${query}`, { timeout: 90000 });
  await page.locator(figure).first().waitFor();
  await page.waitForTimeout(1500);
  return page;
}
async function analysis(origin) {
  const page = await pageAt(origin, "pose=parking-raises-wheel&view=thermal");
  try {
    const drawing = page.locator(figure).first();
    await page.waitForFunction((figure) => document.querySelector(`${figure}[data-view="thermal"]`)?.getAttribute("tabindex") === "0", figure, { timeout: 90000 });
    const described = await drawing.getAttribute("aria-describedby");
    assert.ok(described, "figure exposes its accessible values table");
    const table = await page.locator(`#${described.split(" ")[0]}`).innerText();
    assert.match(table, /surface-temperature/);
    const model = {};
    for (const kind of ["thermal", "structural"]) model[kind] = await page.locator(`[data-inspector="${kind}"]`).innerText();
    const values = [];
    await drawing.focus();
    for (const key of ["ArrowDown", "ArrowDown", "ArrowUp", "Escape"]) {
      await drawing.press(key);
      values.push(await page.locator('[aria-label="Inspector"]').innerText());
    }
    assert.match(values[0], /surface-temperature/);
    assert.notEqual(values[0], values[1]);
    assert.equal(values[0], values[2]);
    assert.doesNotMatch(values[3], /surface-temperature/);
    return { table, model, values };
  } finally { await page.close(); }
}
async function clip(origin) {
  const page = await pageAt(origin, "clip=park-on-stand&view=dark-line");
  try {
    const slider = page.getByRole("slider", { name: "Time", exact: true });
    await slider.waitFor();
    const samples = [];
    for (const time of [0, 1, 2.4]) {
      await slider.fill(String(time));
      await page.waitForFunction(({ selector, time }) => Math.abs(Number(document.querySelector(selector)?.getAttribute("data-time")) - time) < 0.001, { selector: figure, time }, { timeout: 90000 });
      await page.waitForTimeout(1000);
      samples.push({ time, text: await slider.getAttribute("aria-valuetext"), svg: await page.locator(`${figure} svg`).first().evaluate(svg => svg.outerHTML) });
      console.log(JSON.stringify({ origin, clipTime: time, bytes: samples.at(-1).svg.length }));
    }
    assert.notEqual(samples[0].svg, samples[1].svg);
    assert.notEqual(samples[1].svg, samples[2].svg);
    return samples;
  } finally { await page.close(); }
}
try {
  console.log("Comparing accessible analysis against", baseline, candidate);
  const expected = await analysis(baseline);
  const actual = await analysis(candidate);
  assert.deepEqual(actual, expected, "accessible inspection and model results differ");
  console.log("Accessible keyboard inspection, value table and thermal/structural model results match.");
  const expectedClip = await clip(baseline);
  const actualClip = await clip(candidate);
  assert.deepEqual(actualClip, expectedClip, "paused clip samples differ");
  assert.deepEqual(errors, []);
  console.log("Paused clip frames and seek labels match.");
} finally { await browser.close(); }
