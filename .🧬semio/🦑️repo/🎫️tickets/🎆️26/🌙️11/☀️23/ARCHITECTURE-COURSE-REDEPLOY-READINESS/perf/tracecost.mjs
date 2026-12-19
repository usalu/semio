/** 🔬️ Sums the main-thread rendering work of a load by kind (style recalculation, layout, paint, script) from a Chrome trace, and lists the largest single UpdateLayoutTree and Layout events with their element counts. Usage: node tracecost.mjs <profile> <origin> [returning] */
import { open, sleep } from "./lib.mjs";
const [profile = "mobile", origin, returning] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: Number(process.env.PERF_CPU ?? 4) });
if (returning) await s.context.addInitScript(`localStorage.setItem("semio.course.architecture.introduced","true");localStorage.setItem("semio.course.architecture.preferences",JSON.stringify({locale:"en"}));`);
const events = [];
s.cdp.on("Tracing.dataCollected", (e) => events.push(...e.value));
await s.cdp.send("Tracing.start", { traceConfig: { includedCategories: ["devtools.timeline", "disabled-by-default-devtools.timeline", "blink", "v8"] }, transferMode: "ReportEvents" });
await s.goto(); if (process.env.PERF_CSS) await s.page.waitForSelector('html').then(() => s.page.addStyleTag({ content: process.env.PERF_CSS })); await sleep(8000);
const done = new Promise((r) => s.cdp.once("Tracing.tracingComplete", r));
await s.cdp.send("Tracing.end"); await done;
const sums = {}; const big = [];
for (const e of events) {
  if (e.ph !== "X" || e.dur === undefined) continue;
  if (!["UpdateLayoutTree", "Layout", "Paint", "PrePaint", "Layerize", "Commit", "FunctionCall", "EvaluateScript", "v8.compile", "RunTask", "ParseHTML", "UpdateLayer"].includes(e.name)) continue;
  sums[e.name] = (sums[e.name] ?? 0) + e.dur / 1000;
  if (["UpdateLayoutTree", "Layout"].includes(e.name) && e.dur > 8000) big.push({ n: e.name, ms: +(e.dur / 1000).toFixed(1), ts: +(e.ts / 1000).toFixed(0), args: JSON.stringify(e.args?.beginData ?? e.args?.elementCount ?? e.args?.endData ?? "").slice(0, 160) });
}
const worst = events.filter((e) => e.ph === "X" && e.name === "Layout").sort((a, b) => b.dur - a.dur)[0];
if (worst) { const inside = events.filter((e) => e.ph === "X" && e.tid === worst.tid && e.ts >= worst.ts && e.ts + (e.dur ?? 0) <= worst.ts + worst.dur && e !== worst && (e.dur ?? 0) > 1500); const start = events.find((e) => e.name === "navigationStart")?.ts ?? 0; const shapes = events.filter((e) => e.ph === "X" && e.name === "InlineNode::ShapeTextIncludingFirstLine" && e.ts >= worst.ts && e.ts <= worst.ts + worst.dur); console.log("shape calls", shapes.length, "total ms", Math.round(shapes.reduce((a, e) => a + e.dur, 0) / 1000));
  console.log("worst layout at +" + Math.round((worst.ts - start) / 1000) + "ms dur", Math.round(worst.dur / 1000), "inside:", JSON.stringify(inside.map((e) => [e.name, Math.round(e.dur / 1000), JSON.stringify(e.args).slice(0, 120)]))); const before = events.filter((e) => e.ph === "X" && e.tid === worst.tid && e.ts < worst.ts && e.ts + (e.dur ?? 0) > worst.ts - 1000 && e !== worst).map((e) => [e.name, Math.round((e.dur ?? 0) / 1000)]); console.log("overlapping before:", JSON.stringify(before.slice(0, 12))); }
console.log(JSON.stringify(Object.fromEntries(Object.entries(sums).map(([k, v]) => [k, +v.toFixed(0)]))));
big.sort((a, b) => a.ts - b.ts); for (const b of big) console.log(JSON.stringify(b));
await s.browser.close();
