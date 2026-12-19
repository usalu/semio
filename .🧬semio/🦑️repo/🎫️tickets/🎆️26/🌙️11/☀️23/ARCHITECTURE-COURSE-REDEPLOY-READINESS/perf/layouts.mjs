/** 📐️ Traces a cold load (4x CPU, Slow 4G) and lists every Layout, UpdateLayoutTree and Paint event of the main thread with its duration, the number of objects laid out and the forcing script frame. Usage: node layouts.mjs [profile] [origin] [minMs] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6066" });
const { page, cdp } = s;
const min = Number(process.argv[4] ?? 8);
const events = [];
cdp.on("Tracing.dataCollected", (e) => events.push(...e.value));
const done = new Promise((r) => cdp.once("Tracing.tracingComplete", r));
await cdp.send("Tracing.start", { traceConfig: { includedCategories: ["devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-devtools.timeline.stack", "v8.execute", "blink.user_timing", "disabled-by-default-devtools.timeline.invalidationTracking"] }, transferMode: "ReportEvents" });
await s.goto();
await page.waitForFunction(() => document.querySelector("[data-layered-overview] [data-layered-card]"), null, { timeout: 180000, polling: 500 });
await sleep(6000);
await cdp.send("Tracing.end");
await done;
const main = events.find((e) => e.name === "thread_name" && e.args?.name === "CrRendererMain");
const t0 = events.find((e) => e.name === "navigationStart")?.ts ?? Math.min(...events.filter((e) => e.ts).map((e) => e.ts));
const mine = events.filter((e) => e.tid === main?.tid && e.pid === main?.pid && e.ph === "X");
const sum = {};
for (const n of ["Layout", "UpdateLayoutTree", "Paint", "PrePaint", "Layerize", "FunctionCall", "EvaluateScript", "RunTask"]) sum[n] = Math.round(mine.filter((e) => e.name === n).reduce((a, e) => a + e.dur, 0) / 1000);
console.log("sum ms", JSON.stringify(sum));
for (const e of mine.filter((e) => (e.name === "Layout" || e.name === "UpdateLayoutTree") && e.dur >= min * 1000)) {
  const trace = events.filter((x) => x.name === "TraceEvent" || false);
  console.log(Math.round((e.ts - t0) / 1000), e.name, Math.round(e.dur / 1000), "ms", JSON.stringify({ dirty: e.args?.beginData?.dirtyObjects, total: e.args?.beginData?.totalObjects, elementCount: e.args?.elementCount, root: e.args?.beginData?.root, stack: (e.args?.beginData?.stackTrace ?? []).slice(0, 3).map((f) => `${f.functionName}@${(f.url || "").split("/").pop()}:${f.lineNumber}:${f.columnNumber}`) }));
}
if (process.env.WINDOW) {
  const [from, to] = process.env.WINDOW.split("-").map(Number);
  const inside = mine.filter((e) => (e.ts - t0) / 1000 >= from && (e.ts - t0) / 1000 <= to && e.dur >= 3000 && e.name !== "RunTask").sort((a, b) => a.ts - b.ts);
  for (const e of inside) console.log(Math.round((e.ts - t0) / 1000), e.name, Math.round(e.dur / 1000), JSON.stringify(e.args?.data ? { fn: e.args.data.functionName, url: (e.args.data.url || "").split("/").pop(), type: e.args.data.type, id: e.args.data.timerId } : {}).slice(0, 160));
}
if (process.env.INVAL) {
  const [from, to] = process.env.INVAL.split("-").map(Number);
  const tally = new Map();
  for (const e of events.filter((e) => /Invalidat|Schedule/u.test(e.name) && !/:has\(\)/u.test(e.args?.data?.reason ?? "") && (e.ts - t0) / 1000 >= from && (e.ts - t0) / 1000 <= to)) {
    const d = e.args?.data ?? {};
    const k = `${e.name} ${d.reason ?? ""} ${d.nodeName ?? ""} ${d.extraData ?? ""} ${(d.stackTrace ?? []).slice(0, 2).map((f) => `${f.functionName}@${f.lineNumber}:${f.columnNumber}`).join(",")}`;
    tally.set(k, (tally.get(k) ?? 0) + 1);
  }
  for (const [k, n] of [...tally].sort((a, b) => b[1] - a[1]).slice(0, 25)) console.log(n, k.slice(0, 220));
}
await s.browser.close();
