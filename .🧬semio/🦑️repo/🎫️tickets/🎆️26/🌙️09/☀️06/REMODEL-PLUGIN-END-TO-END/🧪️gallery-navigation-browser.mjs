/** 📐️ Measures layout reads during keyboard navigation in a large mounted photo grid. */
import assert from "node:assert/strict";
import { join } from "node:path";
import { chunk } from "lodash-es";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import fixture from "./🧫️gallery.json";

const { items, cases } = fixture.navigationBudget;
const asset = await Bun.build({ entrypoints: [join(import.meta.dir, "📜️gallery-mount.tsx")], target: "browser" });
if (!asset.success) throw Error(asset.logs.join("\n"));

for (const row of cases) {
  const horizontal = row.key === "ArrowLeft" || row.key === "ArrowRight";
  const direction = row.key === "ArrowLeft" || row.key === "ArrowUp" ? -1 : 1;
  const rows = chunk(Array.from({ length: items }, (_, index) => index), row.columns);
  const line = Math.floor(row.start / row.columns);
  const column = row.start % row.columns;
  const index = column + direction * (row.direction === "rtl" ? -1 : 1);
  const destination = horizontal ? rows[line][index] : rows[line + direction]?.[Math.min(column, (rows[line + direction]?.length ?? 0) - 1)];
  assert.equal(destination ?? row.start, row.focus, "independent row oracle");
}

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    if (new URL(request.url).pathname === "/gallery.js") return new Response(asset.outputs[0], { headers: { "content-type": "text/javascript" } });
    return new Response('<!doctype html><meta charset="utf-8"><div id="root"></div><script type="module" src="/gallery.js"></script>', { headers: { "content-type": "text/html; charset=utf-8" } });
  },
});
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
  const { chromium, webkit } = await import("@playwright/test");
  const browser = await (process.env.SEMIO_GALLERY_BROWSER === "webkit" ? webkit : chromium).launch({ headless: true });
  try {
    const page = await browser.newPage();
    await page.goto(new URL("/?navigation-budget", server.url).href);
    const gallery = page.locator("#root");
    await page.waitForFunction(count => document.querySelectorAll("#root button").length === count, items);
    const observed = [];
    for (const row of cases) {
      await page.evaluate(({ columns, direction, start }) => {
        const grid = document.querySelector("#root ul");
        grid.style.display = "grid";
        grid.style.gridTemplateColumns = "repeat(" + columns + ", 1fr)";
        grid.dir = direction ?? "ltr";
        grid.querySelectorAll("button")[start].focus();
        const original = HTMLElement.prototype.getBoundingClientRect;
        const instrument = { reads: 0, restore: () => { HTMLElement.prototype.getBoundingClientRect = original; } };
        window.galleryMeasurements = instrument;
        HTMLElement.prototype.getBoundingClientRect = function () {
          if (grid.contains(this)) instrument.reads++;
          return original.call(this);
        };
      }, row);
      await page.keyboard.press(row.key);
      const result = await page.evaluate(() => {
        const { reads, restore } = window.galleryMeasurements;
        restore();
        delete window.galleryMeasurements;
        return { reads, focused: Number(document.activeElement.getAttribute("aria-label")) };
      });
      assert.equal(result.focused, row.focus);
      assert.ok(result.reads <= row.maximumMeasurements, row.key + " performed " + result.reads + " layout measurements, allowed " + row.maximumMeasurements);
      observed.push(result.reads);
    }
    assert.equal(await gallery.getAttribute("data-activations"), null);
    console.log(JSON.stringify({ photos: items, cases: cases.length, measurements: observed }));
  } finally {
    await browser.close();
  }
} finally {
  server.stop(true);
}
