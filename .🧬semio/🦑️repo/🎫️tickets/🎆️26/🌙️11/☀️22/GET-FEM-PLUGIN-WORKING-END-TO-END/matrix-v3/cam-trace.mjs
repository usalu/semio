/** 🛰️ Camera CDP trace probe: input dispatch to presented frame via Chromium trace events. Usage: node cam-trace.mjs <outdir> <app> <wheel|drag> */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "viewer3d", what = "wheel"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
try {
  await x.boot(240000); await x.stable(x.app.modelClip, 6000, 150); await x.page.mouse.move(...x.app.wheel); await sleep(600);
  const cdp = await x.context.newCDPSession(x.page), events = [];
  cdp.on("Tracing.dataCollected", e => events.push(...e.value));
  const done = new Promise(r => cdp.once("Tracing.tracingComplete", r));
  await cdp.send("Tracing.start", { traceConfig: { includedCategories: ["devtools.timeline", "benchmark", "viz", "cc", "gpu", "latency", "input", "disabled-by-default-devtools.timeline.frame", "disabled-by-default-devtools.timeline.invalidationTracking", "disabled-by-default-devtools.timeline", "blink", "toplevel"] } });
  await sleep(300);
  if (what === "wheel") await x.page.mouse.wheel(0, -500);
  else { await x.page.mouse.move(500, 600); await x.page.mouse.down(); await sleep(200); for (let i = 1; i <= 6; i++) { await x.page.mouse.move(500 + i * 15, 600); await sleep(100); } await x.page.mouse.up(); }
  await sleep(1200); await cdp.send("Tracing.end"); await done;
  const ev = events.filter(e => e.ts && e.name);
  const first = ev.filter(e => e.name === "EventDispatch" && e.args?.data?.type === (what === "wheel" ? "wheel" : "pointermove")).sort((a, b) => a.ts - b.ts)[0];
  const t0 = first.ts; const keep = new Set(["ScheduleStyleRecalculation", "StyleRecalcInvalidationTracking", "EventDispatch", "FunctionCall", "RunTask", "UpdateLayoutTree", "Layout", "Paint", "PrePaint", "Commit", "BeginMainThreadFrame", "DrawFrame", "Display::DrawAndSwap", "SwapBuffers", "ProxyMain::BeginMainFrame", "LayerTreeHostImpl::PrepareToDraw", "FireAnimationFrame", "RequestAnimationFrame", "PipelineReporter", "ActivateLayerTree", "BeginFrame", "SubmitCompositorFrame", "GpuChannel::OnMessageReceived", "Frame", "RunMicrotasks", "TimerFire", "EventLatency", "InputLatency::MouseWheel", "InputLatency::MouseMove"]);
  const rows = ev.filter(e => e.ts >= t0 - 2000 && e.ts < t0 + 1200000 && keep.has(e.name) && (e.ph === "X" || e.ph === "b" || e.ph === "I" || e.ph === "n")).filter(e => e.name !== "RunTask" || e.dur > 3000).sort((a, b) => a.ts - b.ts);
  writeFileSync(`${out}/trace-${what}.txt`, rows.map(e => `${((e.ts - t0) / 1000).toFixed(1).padStart(8)} ${e.ph} ${e.name} ${e.name === "StyleRecalcInvalidationTracking" ? JSON.stringify([e.args?.data?.reason, e.args?.data?.extraData, e.args?.data?.nodeName, e.args?.data?.selectorPart]) : ""} ${e.args?.elementCount ?? e.args?.beginData?.dirtyObjects ?? e.args?.data?.stackTrace?.[0]?.functionName ?? ""} dur=${e.dur ? (e.dur / 1000).toFixed(1) : "-"} pid=${e.pid} ${e.name === "EventDispatch" ? e.args?.data?.type : ""}${e.name === "PipelineReporter" ? JSON.stringify(e.args?.chrome_frame_reporter ?? "").slice(0, 100) : ""}`).join("\n"));
  console.log(rows.length, "rows");
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
