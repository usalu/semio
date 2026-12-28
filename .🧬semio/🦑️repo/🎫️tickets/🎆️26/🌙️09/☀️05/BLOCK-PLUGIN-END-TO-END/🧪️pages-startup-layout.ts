import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.equal(origin.hostname, "127.0.0.1");
const destination = process.env.SEMIO_BROWSER_METRICS;
assert.ok(destination, "Use the receipt-pinning candidate wrapper");
const route = process.env.SEMIO_STARTUP_ROUTE ?? "block3d";
assert.ok(["block3d", "block5d"].includes(route));
const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
try {
 const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
 const page = await context.newPage();
 const cdp = await context.newCDPSession(page);
 const completed = new Promise<string | undefined>(resolve => cdp.once("Tracing.tracingComplete", data => resolve(data.stream)));
 await cdp.send("Tracing.start", {
  transferMode: "ReturnAsStream",
  traceConfig: { recordMode: "recordUntilFull", includedCategories: [
   "devtools.timeline",
   "disabled-by-default-devtools.timeline.stack",
   "blink.user_timing",
  ] },
 });
 const url = new URL("/" + route + "/", origin);
 url.searchParams.set("example", forest.example);
 try {
  assert.ok((await page.goto(url.href))?.ok());
  await page.locator(`[data-surface-id="window:${route}-world"]:visible canvas`).first().waitFor({ timeout: 45_000 });
  await page.waitForFunction(asset => (performance.getEntriesByName(asset, "resource") as PerformanceResourceTiming[])
   .some(entry => entry.responseEnd > 0), new URL(forest.delivery, origin).href, { timeout: 30_000 });
  await page.evaluate(() => performance.mark("semio-world-asset-and-canvas-observed"));
 } finally {
  await cdp.send("Tracing.end");
 }
 const stream = await completed;
 assert.ok(stream, "Chromium did not return the trace stream");
 const chunks: Buffer[] = [];
 let length = 0;
 try {
  while (true) {
   const read = await cdp.send("IO.read", { handle: stream, size: 1024 * 1024 });
   const chunk = Buffer.from(read.data, read.base64Encoded ? "base64" : "utf8");
   length += chunk.length;
   assert.ok(length <= 32 * 1024 * 1024, "Startup trace exceeded 32 MiB");
   chunks.push(chunk);
   if (read.eof) break;
  }
 } finally {
  await cdp.send("IO.close", { handle: stream });
 }
 const { traceEvents } = JSON.parse(Buffer.concat(chunks).toString());
 const marker = traceEvents.find(event => event.name === "semio-world-asset-and-canvas-observed");
 assert.ok(marker, "The trace does not contain the World readiness mark");
 const relevant = new Set([
  "EventDispatch", "FunctionCall", "UpdateLayoutTree", "Layout", "ScheduleStyleRecalculation",
  "InvalidateLayout", "StyleRecalcInvalidationTracking", "StyleInvalidatorInvalidationTracking",
  "LayoutInvalidationTracking", "ParseHTML", "RunTask",
 ]);
 const events = traceEvents.filter(event => event.pid === marker.pid && event.tid === marker.tid &&
  event.ts <= marker.ts && relevant.has(event.name));
 const layoutEvents = events.filter(event => ["UpdateLayoutTree", "Layout"].includes(event.name) && event.dur > 0);
 assert.ok(layoutEvents.length, "No main-thread layout events were captured");
 await mkdir(dirname(destination), { recursive: true });
 await writeFile(destination, JSON.stringify({
  version: 1, scenario: "startup-layout", route, marker, events,
 }));
 console.log(JSON.stringify({ route, layoutEvents: layoutEvents.length, bytes: length, report: destination }));
} finally {
 await browser.close();
}
