import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { chromium } from "playwright";

const root = new URL(process.argv[2] ?? "http://127.0.0.1:18765").origin;
const { entries } = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json", "utf8"));
const scales = [50, 100, 200, 500];
const viewpoints = ["elevation", "front", "plan"];
const input = entries.map((row, index) => {
  const scale = scales[index % scales.length];
  const viewpoint = viewpoints[Math.floor(index / scales.length) % viewpoints.length];
  const style = row.styles[Math.floor(index / (scales.length * viewpoints.length)) % row.styles.length];
  const query = new URLSearchParams({ view: "light-solid", vp: viewpoint, st: style, scale: String(scale) });
  if (row.poses.length > 0) query.set("pose", row.poses[0]);
  return { route: `#/${row.category}/${row.id}?${query}`, scale, viewpoint, id: row.id };
});

const browser = await chromium.launch({ channel: "chrome", headless: true });
let checked = 0;
const failures = [];

async function check(batch) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("response", (response) => {
    if (response.status() >= 400 && new URL(response.url()).origin === root) errors.push(`${response.status()} ${response.url()}`);
  });
  try {
    for (const { route, scale, viewpoint, id } of batch) {
      errors.length = 0;
      try {
        await page.goto(root + "/" + route, { waitUntil: "domcontentloaded" });
        const figure = page.locator(`[data-viewer] [data-stage]:not([aria-busy="true"]) [data-asset="${id}"][data-viewpoint="${viewpoint}"] svg:visible`).first();
        await figure.waitFor({ timeout: 20_000 });
        await page.waitForFunction((denominator) => {
          const text = document.querySelector("[data-viewer]")?.innerText ?? "";
          return text.includes(`1:${denominator}`) && !/Loading the .* rendition/i.test(text);
        }, scale, { timeout: 10_000 });
        assert.deepEqual(errors, []);
      } catch (error) {
        failures.push({ route, message: error.message.split("\n")[0], errors: [...errors] });
      } finally {
        checked++;
        if (checked % 50 === 0) console.log({ checked, total: input.length, failures: failures.length });
      }
    }
  } finally {
    await page.close();
  }
}

try {
  for (let offset = 0; offset < input.length; offset += 24) {
    await Promise.all([check(input.slice(offset, offset + 12)), check(input.slice(offset + 12, offset + 24))]);
  }
  console.log({ checked, failures });
  if (failures.length > 0) process.exitCode = 1;
} finally {
  await browser.close();
}
