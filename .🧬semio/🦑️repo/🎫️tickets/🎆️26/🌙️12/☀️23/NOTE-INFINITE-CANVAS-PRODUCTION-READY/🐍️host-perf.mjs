/** ⏱️ Frame times of the ink canvas at 5,000 blocks against the stand-in harness. */
import { chromium } from "playwright";

const base = process.env.SEMIO_HARNESS_URL ?? "http://127.0.0.1:6087/";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=metal", "--ignore-gpu-blocklist"] });
const open = async (query) => {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  page.on("pageerror", (error) => console.log("pageerror", String(error)));
  await page.goto(base + query);
  await page.waitForSelector("[data-ink-block-id]");
  await page.waitForTimeout(1500);
  if (process.env.SEMIO_PERF_WITHOUT_STYLE_SELECTORS === "1")
    await page.evaluate(() => {
      const walk = (rules) => {
        for (const rule of rules) {
          if (rule.selectorText?.includes("[style*")) rule.selectorText = rule.selectorText.split(/,(?![^(]*\))/).filter((part) => !part.includes("[style*")).join(",") || "never-matches";
          if (rule.cssRules) walk(rule.cssRules);
        }
      };
      for (const sheet of document.styleSheets) walk(sheet.cssRules);
    });
  return page;
};
const measure = async (page, label, drive) => {
  await page.evaluate(() => {
    window.frames_ = [];
    let last = 0;
    const tick = (now) => {
      if (last) window.frames_.push(now - last);
      last = now;
      window.raf_ = requestAnimationFrame(tick);
    };
    window.raf_ = requestAnimationFrame(tick);
    window.long_ = [];
    window.observer_ = new PerformanceObserver((list) => window.long_.push(...list.getEntries().map((e) => e.duration)));
    window.observer_.observe({ entryTypes: ["longtask"] });
  });
  await drive();
  const { frames, long, mounted } = await page.evaluate(() => {
    cancelAnimationFrame(window.raf_);
    window.observer_.disconnect();
    return { frames: window.frames_, long: window.long_, mounted: document.querySelectorAll('[data-surface-id="main"] [data-ink-block-id]').length };
  });
  const sorted = [...frames].sort((a, b) => a - b);
  const at = (q) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))]?.toFixed(1);
  console.log(`${label}: frames ${frames.length} p50 ${at(0.5)} p95 ${at(0.95)} max ${at(1)} ms, long tasks ${long.length} (max ${Math.max(0, ...long).toFixed(0)}), mounted ${mounted}`);
};
const frame = (page) => page.evaluate(() => new Promise((r) => requestAnimationFrame(r)));

let page = await open("?n=5000");
await page.mouse.move(800, 500);
await measure(page, "pan", async () => {
  for (let i = 0; i < 120; i++) {
    await page.mouse.wheel(i < 60 ? 23 : -23, i % 60 < 30 ? 31 : -11);
    await frame(page);
  }
});
await measure(page, "zoom", async () => {
  await page.keyboard.down("Control");
  for (let i = 0; i < 120; i++) {
    await page.mouse.wheel(0, i < 60 ? 3 : -3);
    await frame(page);
  }
  await page.keyboard.up("Control");
});
await page.keyboard.down("Control");
for (let i = 0; i < 6; i++) await page.mouse.wheel(0, 30);
await page.keyboard.up("Control");
await page.waitForTimeout(500);
console.log("zoom for far pan", await page.evaluate(() => window.standIn.scene.doc.camera.zoom));
await measure(page, "pan zoomed out", async () => {
  for (let i = 0; i < 90; i++) {
    await page.mouse.wheel(i < 45 ? 19 : -19, 7);
    await frame(page);
  }
});
await page.close();

page = await open("?n=5000&selected");
const box = await page.locator('[data-ink-block-id="b2"]').boundingBox();
await page.mouse.move(box.x + 20, box.y + 20);
await page.mouse.down();
await measure(page, "drag 200 selected", async () => {
  for (let i = 1; i <= 120; i++) {
    await page.mouse.move(box.x + 20 + Math.sin(i / 10) * 200, box.y + 20 + i);
    await frame(page);
  }
});
await page.mouse.up();
await page.close();

page = await open("?n=5000");
await page.locator("button", { hasText: /^pencil$/ }).click();
await page.evaluate(() => {
  window.latency_ = [];
  const root = document.querySelector('[data-surface-id="main"]');
  root.addEventListener("pointermove", (event) => {
    if (!event.buttons) return;
    const started = performance.now();
    requestAnimationFrame(() => setTimeout(() => window.latency_.push(performance.now() - started), 0));
  }, true);
});
await page.mouse.move(300, 300);
await page.mouse.down();
await measure(page, "pencil", async () => {
  for (let i = 1; i <= 300; i++) {
    await page.mouse.move(300 + i * 3, 300 + Math.sin(i / 8) * 120);
    await frame(page);
  }
});
await page.mouse.up();
const latency = (await page.evaluate(() => window.latency_)).sort((a, b) => a - b);
console.log(`pencil input to painted frame: p50 ${latency[latency.length >> 1].toFixed(1)} p95 ${latency[Math.floor(latency.length * 0.95)].toFixed(1)} max ${latency.at(-1).toFixed(1)} ms over ${latency.length} moves`);
await browser.close();
