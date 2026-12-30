/** 🪟️ Time selection changes in the three-view sheet and the architectural drawing set. */
import assert from "node:assert/strict";
import { chromium } from "playwright";

const origin = process.argv[2] ?? "http://127.0.0.1:18765";
const bicycle = "#/humans/person-pushing-bicycle?vp=front&scale=50&vl=all&view=dark-line";
const house = "#/houses/twin-cantilever-house?scale=50";
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const [mode, initial, target, selector] of [
    ["three-view-pose", `${bicycle}&pose=walk-heel-strike-l`, `${bicycle}&pose=parking-raises-wheel`, "[data-three-views] [data-staffage-figure][data-viewpoint=front] svg"],
    ["house-drawing", `${house}&vl=set`, null, "[data-stage] [data-drawing] svg"],
  ]) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce" });
    try {
      await page.addInitScript(() => {
        globalThis.layoutTasks = [];
        new PerformanceObserver((list) => globalThis.layoutTasks.push(...list.getEntries().map(({ startTime, duration }) => ({ startTime, duration })))).observe({ type: "longtask", buffered: true });
      });
      await page.goto(`${origin}/${initial}`);
      const startSelector = target === null ? "[data-drawing-stepper] button" : selector;
      await page.locator(startSelector).first().waitFor({ timeout: 45_000 });
      const measurement = await page.evaluate(async ({ target, selector }) => {
        const previous = document.querySelector(selector)?.outerHTML;
        const start = performance.now();
        let frame = start;
        let maxGap = 0;
        let observing = true;
        const tick = (now) => {
          maxGap = Math.max(maxGap, now - frame);
          frame = now;
          if (observing) requestAnimationFrame(tick);
        };
        requestAnimationFrame(tick);
        if (target === null) document.querySelector('[data-drawing-stepper] button[aria-keyshortcuts="PageDown"]').click();
        else location.hash = target;
        while (performance.now() - start < 30_000) {
          const current = document.querySelector(selector)?.outerHTML;
          if (current !== undefined && current !== previous) break;
          await new Promise(resolve => setTimeout(resolve, 25));
        }
        const elapsed = performance.now() - start;
        await new Promise(resolve => setTimeout(resolve, 120));
        observing = false;
        return { changed: document.querySelector(selector)?.outerHTML !== previous && document.querySelector(selector) !== null, elapsed: Math.round(elapsed), maxGap: Math.round(maxGap), longestTask: Math.max(0, ...globalThis.layoutTasks.filter(task => task.startTime >= start).map(task => Math.round(task.duration))) };
      }, { target, selector });
      console.log(JSON.stringify({ mode, ...measurement }));
      assert.equal(measurement.changed, true, mode);
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
