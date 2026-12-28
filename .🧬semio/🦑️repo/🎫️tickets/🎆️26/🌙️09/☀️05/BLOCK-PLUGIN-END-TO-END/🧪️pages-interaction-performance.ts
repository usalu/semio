import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const destination = process.env.SEMIO_BROWSER_METRICS;
assert.ok(destination, "Use the receipt-pinning candidate wrapper");
const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
const measurements: object[] = [];
try {
 for (const [route, surface] of [["block3d", "window:block3d-world"], ["block5d", "window:block5d-world"]] as const) {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  try {
   const page = await context.newPage(), url = new URL(`/${route}/`, origin); url.searchParams.set("example", forest.example);
   assert.ok((await page.goto(url.href))?.ok());
   const world = page.locator(`[data-surface-id="${surface}"][data-meshes-json*=${JSON.stringify(forest.identity)}]:visible`).first(), canvas = world.locator("canvas").first();
   await canvas.waitFor({ timeout: 45_000 }); await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
   await page.waitForTimeout(1500);
   const rect = await canvas.boundingBox(); assert.ok(rect && rect.width > 40 && rect.height > 40);
   const sample = () => page.evaluate(() => new Promise<{ intervals: number[]; longTasks: number[] }>(resolve => {
    const intervals: number[] = [], longTasks: number[] = []; let previous = 0, start = 0;
    const observer = new PerformanceObserver(list => { for (const entry of list.getEntries()) longTasks.push(entry.duration); });
    try { observer.observe({ type: "longtask", buffered: false }); } catch {}
    function frame(now: number) { if (!start) start = now; if (previous) intervals.push(now - previous); previous = now; if (now - start < 2200) requestAnimationFrame(frame); else { observer.disconnect(); resolve({ intervals, longTasks }); } }
    requestAnimationFrame(frame);
   }));
   const summarize = (value: { intervals: number[]; longTasks: number[] }) => { const sorted = [...value.intervals].sort((a,b) => a-b); return { frames: sorted.length, medianMs: sorted[Math.floor(sorted.length * .5)] ?? null, p95Ms: sorted[Math.floor(sorted.length * .95)] ?? null, maxMs: sorted.at(-1) ?? null, over32ms: sorted.filter(x => x > 32).length, longTasks: value.longTasks.length, longTaskMaxMs: Math.max(0, ...value.longTasks) }; };
   const idle = summarize(await sample());
   const hoverSample = sample(); for (let i=0;i<60;i++) { await page.mouse.move(rect.x + rect.width * (.2 + .6 * i / 59), rect.y + rect.height * (.48 + .16 * Math.sin(i / 6))); await page.waitForTimeout(25); } const hover = summarize(await hoverSample);
   const before = await world.getAttribute("data-viewport-camera-json"); await page.mouse.move(rect.x + rect.width / 2, rect.y + rect.height / 2);
   const zoomSample = sample(); for (let i=0;i<12;i++) { await page.mouse.wheel(0, i < 8 ? -60 : 60); await page.waitForTimeout(100); } const zoom = summarize(await zoomSample);
   const after = await world.getAttribute("data-viewport-camera-json");
   measurements.push({ route, idle, hover, zoom, cameraBefore: before, cameraAfter: after, cameraChanged: before !== after, viewport: { width: rect.width, height: rect.height } });
  } finally { await context.close(); }
 }
} finally { await browser.close(); }
await mkdir(dirname(destination), { recursive: true });
await writeFile(destination, JSON.stringify({ version: 1, measuredAt: new Date().toISOString(), scenario: "interaction-performance", measurements }, null, 2));
console.log(`Optional interaction measurements: ${destination}`);
