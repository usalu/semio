import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const destination = process.env.SEMIO_BROWSER_METRICS;
assert.ok(destination, "Use the receipt-pinning candidate wrapper");
const delivery = new URL(forest.delivery, origin).href;
type StartupScript = { path: string; functionName: string; invoker: string; invokerType: string; sourceOffset: number; duration: number; styleMs: number };
type SlowFrame = { at: number; duration: number; blockingMs: number; scripts: StartupScript[] };
type FrameTiming = PerformanceEntry & { blockingDuration: number; scripts: Array<{
 sourceURL: string; sourceFunctionName: string; sourceCharPosition: number; invoker: string; invokerType: string; duration: number; forcedStyleAndLayoutDuration: number;
}> };
type Trace = {
 frames: Array<[number, number]>;
 longTasks: Array<[number, number]>;
 slowFrames: SlowFrame[];
 scriptAttribution: boolean;
};
type BrowserWindow = Window & { stopSemioStartupTrace: () => Trace };

const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
const measurements: object[] = [];
try {
 for (const [route, surface] of [["block3d", "window:block3d-world"], ["block5d", "window:block5d-world"]] as const) {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  try {
   const page = await context.newPage(), url = new URL(`/${route}/`, origin); url.searchParams.set("example", forest.example);
   await page.addInitScript(() => {
    const scriptAttribution = PerformanceObserver.supportedEntryTypes.includes("long-animation-frame");
    const trace: Trace = { frames: [], longTasks: [], slowFrames: [], scriptAttribution };
    const gatherFrames = (entries: PerformanceEntry[]) => {
     for (const entry of entries as FrameTiming[]) {
      trace.slowFrames.push({
       at: entry.startTime, duration: entry.duration, blockingMs: entry.blockingDuration,
       scripts: entry.scripts.map(script => ({
        path: script.sourceURL ? new URL(script.sourceURL, location.href).pathname : "",
        functionName: script.sourceFunctionName, sourceOffset: script.sourceCharPosition,
        invoker: script.invoker, invokerType: script.invokerType,
        duration: script.duration, styleMs: script.forcedStyleAndLayoutDuration,
       })),
      });
     }
    };
    const slowFrames = scriptAttribution ? new PerformanceObserver(list => gatherFrames(list.getEntries())) : undefined;
    slowFrames?.observe({ type: "long-animation-frame", buffered: true });
    const gather = (entries: PerformanceEntry[]) => {
     for (const entry of entries) trace.longTasks.push([entry.startTime, entry.duration]);
    };
    const observer = new PerformanceObserver(list => gather(list.getEntries()));
    observer.observe({ type: "longtask", buffered: true });
    let frameId = 0, previous = 0;
    const frame = (now: number) => {
     if (previous && trace.frames.length < 4096) trace.frames.push([previous, now - previous]);
     previous = now;
     frameId = requestAnimationFrame(frame);
    };
    frameId = requestAnimationFrame(frame);
    (window as BrowserWindow).stopSemioStartupTrace = () => {
     cancelAnimationFrame(frameId);
     gather(observer.takeRecords());
     observer.disconnect();
     if (slowFrames) {
      gatherFrames(slowFrames.takeRecords());
      slowFrames.disconnect();
     }
     return trace;
    };
   });
   assert.ok((await page.goto(url.href))?.ok());
   const world = page.locator(`[data-surface-id="${surface}"][data-meshes-json*=${JSON.stringify(forest.identity)}]:visible`).first(), canvas = world.locator("canvas").first();
   await canvas.waitFor({ timeout: 45_000 }); await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
   const startup = await page.evaluate(async path => {
    const resource = () => (performance.getEntriesByName(path, "resource") as PerformanceResourceTiming[])
     .find(entry => entry.responseEnd > 0);
    const canvasReadyAt = performance.now();
    const deadline = canvasReadyAt + 30_000;
    while (!resource() && performance.now() < deadline) await new Promise(resolve => setTimeout(resolve, 25));
    const entry = resource();
    if (!entry) throw new Error("The authored forest asset did not complete");
    const { fetchStart, responseStart, responseEnd, transferSize, decodedBodySize } = entry;
    await new Promise(resolve => setTimeout(resolve, 500));
    const trace = (window as BrowserWindow).stopSemioStartupTrace();
    const summarizeWindow = (start: number, end: number) => {
     const overlaps = ([at, duration]: [number, number]) => at < end && at + duration > start;
     const frames = trace.frames.filter(overlaps).map(([, duration]) => duration);
     const tasks = trace.longTasks.filter(overlaps);
     return {
      start, end, frames: frames.length, maxFrameGapMs: frames.length ? Math.max(...frames) : null,
      over32ms: frames.filter(duration => duration > 32).length,
      longTasks: tasks.length, longTaskMaxMs: Math.max(0, ...tasks.map(([, duration]) => duration)),
     };
    };
    const traceEnd = performance.now();
    return {
     canvasReadyAt, fetchStart, responseStart, responseEnd, transferSize, decodedBodySize,
     scriptAttribution: trace.scriptAttribution, slowFrames: trace.slowFrames,
     beforeMeshFetch: summarizeWindow(0, fetchStart),
     meshTransfer: summarizeWindow(fetchStart, responseEnd),
     afterMeshTransfer: summarizeWindow(responseEnd, traceEnd),
    };
   }, delivery);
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
   assert.ok(before && after && before !== after, route + " zoom did not update the World camera");
   measurements.push({ route, startup, idle, hover, zoom, cameraBefore: before, cameraAfter: after, cameraChanged: before !== after, viewport: { width: rect.width, height: rect.height } });
  } finally { await context.close(); }
 }
} finally { await browser.close(); }
await mkdir(dirname(destination), { recursive: true });
await writeFile(destination, JSON.stringify({ version: 1, measuredAt: new Date().toISOString(), scenario: "interaction-performance", measurements }, null, 2));
console.log(`Optional interaction measurements: ${destination}`);
