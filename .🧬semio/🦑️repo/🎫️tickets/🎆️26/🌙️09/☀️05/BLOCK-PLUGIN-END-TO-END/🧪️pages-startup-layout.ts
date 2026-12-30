import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };
import { installStartupRectProbe } from "./🧪️startup-rect-probe.ts";

const origin = new URL(process.argv[2] ?? "");
assert.equal(origin.hostname, "127.0.0.1");
const destination = process.env.SEMIO_BROWSER_METRICS;
assert.ok(destination, "Use the receipt-pinning candidate wrapper");
const route = process.env.SEMIO_STARTUP_ROUTE ?? "block3d";
assert.ok(["block3d", "block5d"].includes(route));
const borderDiagnostics = process.env.SEMIO_STARTUP_BORDER_DIAGNOSTICS === "1";
const borderTarget = process.env.SEMIO_STARTUP_BORDER_TARGET ?? '[data-shared-border-root] :is(button, a[href], input:not([type="hidden"]), select, textarea, [tabindex]:not([tabindex="-1"])):not([disabled])';
const browser = await chromium.launch({ channel: process.argv[3] ?? "chrome" });
try {
 const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
 const page = await context.newPage();
 if (borderDiagnostics) await page.addInitScript(installStartupRectProbe);
 let borderReport: unknown;
 let targetDescription: unknown;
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
  if (borderDiagnostics) {
   await page.evaluate(() => { (globalThis as any).__semioStartupRectProbe.phase("prepare"); });
   await page.mouse.move(0, 0);
   await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
   const handle = await page.evaluateHandle((selector) => {
    for (const element of Array.from(document.querySelectorAll<HTMLElement>(selector)).slice(0, 256)) {
     const rect = element.getBoundingClientRect(), x = rect.left + rect.width / 2, y = rect.top + rect.height / 2;
     if (!element.closest("[data-shared-border-root]") || rect.width <= 0 || rect.height <= 0 || x <= 1 || y <= 1 || x >= innerWidth - 1 || y >= innerHeight - 1 || element.matches(":hover") || document.activeElement === element) continue;
     const hit = document.elementFromPoint(x, y);
     if (hit && (hit === element || element.contains(hit))) return element;
    }
    return null;
   }, borderTarget);
   const target = handle.asElement();
   assert.ok(target, "No visible unobscured shared-border control available for diagnostics");
   const box = await target.boundingBox();
   assert.ok(box, "The diagnostic target has no bounds");
   targetDescription = await target.evaluate(element => {
    const root = element.closest("[data-shared-border-root]");
    const path: string[] = [];
    for (let node: Element | null = element; node && node !== root; node = node.parentElement) {
     const siblings = node.parentElement ? Array.from(node.parentElement.children).filter(sibling => sibling.tagName === node!.tagName) : [node];
     path.unshift(`${node.tagName.toLowerCase()}:nth-of-type(${siblings.indexOf(node) + 1})`);
    }
    return { tag: element.tagName.toLowerCase(), role: element.getAttribute("role"), root: Array.from(document.querySelectorAll("[data-shared-border-root]")).indexOf(root!), path: path.join(" > ") };
   });
   await page.evaluate(() => { (globalThis as any).__semioStartupRectProbe.phase("hover"); performance.mark("semio-border-hover-start"); });
   await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
   await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
   assert.ok(await target.evaluate(element => element.matches(":hover")), "The diagnostic target was not hovered");
   await page.evaluate(() => { performance.mark("semio-border-hover-end"); (globalThis as any).__semioStartupRectProbe.phase("focus"); performance.mark("semio-border-focus-start"); });
   await target.focus();
   await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
   assert.ok(await target.evaluate(element => document.activeElement === element), "The diagnostic target did not receive focus");
   borderReport = await page.evaluate(() => { performance.mark("semio-border-focus-end"); return (globalThis as any).__semioStartupRectProbe.stop(); });
   await handle.dispose();
  }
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
 const focusEnd = borderDiagnostics ? traceEvents.find(event => event.name === "semio-border-focus-end" && event.pid === marker.pid && event.tid === marker.tid) : undefined;
 if (borderDiagnostics) assert.ok(focusEnd, "The trace does not contain the end of the focus phase");
 const interactionEvents = focusEnd ? traceEvents.filter(event => event.pid === marker.pid && event.tid === marker.tid &&
  event.ts > marker.ts && event.ts <= focusEnd.ts && relevant.has(event.name)) : undefined;
 const phaseMarks = borderDiagnostics ? traceEvents.filter(event => event.pid === marker.pid && event.tid === marker.tid &&
  ["semio-border-hover-start", "semio-border-hover-end", "semio-border-focus-start", "semio-border-focus-end"].includes(event.name)) : undefined;
 const layoutEvents = events.filter(event => ["UpdateLayoutTree", "Layout"].includes(event.name) && event.dur > 0);
 assert.ok(layoutEvents.length, "No main-thread layout events were captured");
 await mkdir(dirname(destination), { recursive: true });
 await writeFile(destination, JSON.stringify({
  version: 1, scenario: "startup-layout", route, marker, events,
  ...(borderDiagnostics ? { borderDiagnostics: { selector: borderTarget, target: targetDescription, phases: borderReport, phaseMarks, events: interactionEvents,
   attribution: "All Element.getBoundingClientRect calls grouped by raw caller stack; source-map stacks before attributing to shared-border. Instrumentation perturbs timing." } } : {}),
 }));
 console.log(JSON.stringify({ route, layoutEvents: layoutEvents.length, bytes: length, report: destination }));
} finally {
 await browser.close();
}
