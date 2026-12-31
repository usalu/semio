/** 🖱️ Drives the Pages wheel verifier with known camera behavior in pinned Chromium. */
import assert from "node:assert/strict";
import { join } from "node:path";
import { assertDrawWheelRoundtripV1 } from "./pages-draw-wheel-dec30.mjs";

process.env.PLAYWRIGHT_BROWSERS_PATH = join(process.cwd(), ".🧬semio", "🦑️repo", "⚡️cache", "tools", "ms-playwright");
const { chromium } = await import("playwright");
const browser = await chromium.launch({ headless: true, args: ["--disable-gpu"] });
try {
  for (const drift of [false, true]) {
    const page = await browser.newPage();
    try {
      await page.setContent('<canvas width="640" height="420" style="border: 0"></canvas>');
      await page.evaluate(drift => {
        const canvas = document.querySelector("canvas");
        const paint = canvas.getContext("2d");
        let zoom = 1, translateX = 0, translateY = 0;
        const draw = () => {
          paint.resetTransform();
          paint.fillStyle = "#ececec";
          paint.fillRect(0, 0, 640, 420);
          paint.setTransform(zoom, 0, 0, zoom, translateX, translateY);
          paint.fillStyle = "#870088";
          paint.fillRect(180, 90, 260, 148);
          paint.fillStyle = "#1062ab";
          paint.fillRect(80, 240, 110, 75);
        };
        draw();
        canvas.addEventListener("wheel", event => {
          if (!event.isTrusted) return;
          event.preventDefault();
          const scale = event.deltaY < 0 ? 1.1 : drift ? 0.9 : 1 / 1.1;
          const { left, top } = canvas.getBoundingClientRect();
          const x = event.clientX - left, y = event.clientY - top;
          translateX = x + (translateX - x) * scale;
          translateY = y + (translateY - y) * scale;
          zoom *= scale;
          draw();
        }, { passive: false });
      }, drift);
      const measured = assertDrawWheelRoundtripV1(page, page.locator("canvas"));
      if (drift) await assert.rejects(measured, /Opposing wheel notches left [0-9.]+% of canvas pixels changed/u);
      else {
        const result = await measured;
        assert(result.changedFraction > 0.01 && result.driftFraction === 0);
        console.log("Restored frame", JSON.stringify(result));
      }
    } finally {
      await page.close();
    }
  }
  console.log("Chromium", browser.version(), "accepted the reciprocal sequence and refused cumulative drift");
} finally {
  await browser.close();
}
