import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { activateGuestTrace, writeGuestTrace } from "./guest-trace.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/sp/", import.meta.url));
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init(); 
const tag = process.argv[2] ?? "click";
const cdp = await x.context.newCDPSession(x.page);
await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 200 });
await x.page.addInitScript(() => {
  const T = globalThis.__lat = { ev: [], on: false, sel: 0 };
  const W = Worker.prototype.postMessage; const wk = new WeakSet(); const post = new Map();
  Worker.prototype.postMessage = function (m, ...a) {
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; if (T.on && d?.kind !== "result") T.ev.push([performance.now(), "W", String(d?.kind), JSON.stringify(d, (k, v) => typeof v === "bigint" ? String(v) : v instanceof Uint8Array ? "u8:" + v.length : v).slice(0, 300)]); if (T.on && d?.kind === "result") { for (const p of d.value?.uiPatches ?? []) { T.ev.push([performance.now(), "OPS", String(p.surface?.surface), JSON.stringify(p.ops ?? [], (k, v) => typeof v === "bigint" ? String(v) : v instanceof Uint8Array ? "u8:" + v.length + ":" + new TextDecoder().decode(v.slice(0, 160)).replace(/[^ -~]/g, ".") : v).slice(0, 6000)]); } const up = d.value?.uiPatches ?? []; T.ev.push([performance.now(), "P", d.requestId, "n=" + up.length, up.map(p => { const c = {}; for (const o of p.ops ?? []) { c[o.tag] = (c[o.tag] ?? 0) + 1; } const sz = (p.ops ?? []).map(o => { const v = o.val ?? {}; let n = 0; for (const x of Object.values(v)) if (x instanceof Uint8Array) n += x.length; return n; }).reduce((a, b) => a + b, 0); return (p.surface?.surface) + " rev=" + p.revision + " ops=" + JSON.stringify(c) + " u8bytes=" + sz; }).join(" | ")]); } if (T.on && d?.kind === "result") { const t = d.timings ?? {}; const p = post.get(d.requestId); T.ev.push([performance.now(), "R", d.requestId, p ?? "", "guest=" + ((t.guestLeftAtEpochMs - t.guestEnteredAtEpochMs) || 0).toFixed(0), "wrk=" + ((t.repliedAtEpochMs - t.receivedAtEpochMs) || 0).toFixed(0), "queue=" + ((t.receivedAtEpochMs - t.postedAtEpochMs) || 0).toFixed(0), "polls=" + t.drivePolls, "stop=" + t.driveStopped, "patches=" + t.patches, "status=" + t.status, "spent=" + JSON.stringify(d.value?.retainedReceipt ?? null, (k, v) => typeof v === "bigint" ? String(v) : v).slice(0, 1800), "ing=" + JSON.stringify(d.value?.commandIngress ?? null, (k, v) => typeof v === "bigint" ? String(v) : v).slice(0, 600), "keys=" + Object.keys(d.value ?? {}).join("/"), "ui=" + JSON.stringify((d.value?.uiPatches ?? []).map(p => [p.surface ?? p.surfaceId ?? p.surface_id ?? Object.keys(p).slice(0, 3).join("/"), JSON.stringify(p).length])).slice(0, 200)]); } }); }
    if (T.on && m?.kind) { const ev = m.events?.[0]; T.ev.push([performance.now(), "M", JSON.stringify(m, (k, v) => typeof v === "bigint" ? String(v) : v instanceof Uint8Array ? "u8:" + v.length : v).slice(0, 1500)]); const s = m.kind + ":" + (ev?.kind ?? "") + ":" + (ev?.payload?.surface?.surface ?? ev?.payload?.job ?? ""); post.set(m.requestId, s); T.ev.push([performance.now(), "T", m.requestId, s]); }
    return Reflect.apply(W, this, [m, ...a]);
  };
  for (const t of ["pointerdown", "pointerup"]) addEventListener(t, () => T.ev.push([performance.now(), t]), true);
  new PerformanceObserver(l => { for (const e of l.getEntries()) if (T.on) T.ev.push([e.startTime, "longtask", Math.round(e.duration)]); }).observe({ entryTypes: ["longtask"] });
  try { new PerformanceObserver(l => { for (const e of l.getEntries()) if (T.on) T.ev.push([e.startTime, "LOAF", Math.round(e.duration), "block=" + Math.round(e.blockingDuration), "render=" + Math.round(e.renderStart ? e.startTime + e.duration - e.renderStart : 0), "style=" + Math.round(e.styleAndLayoutStart ? e.startTime + e.duration - e.styleAndLayoutStart : 0), (e.scripts ?? []).map(sc => Math.round(sc.duration) + ":" + (sc.sourceFunctionName || sc.invoker) + "@" + (sc.sourceURL.split("/").pop().slice(0, 30))).join(" ")]); }).observe({ type: "long-animation-frame", buffered: false }); } catch {}
  const poll = () => { if (T.on && !T.sel) { const r = document.querySelector('[id="framework.panelTab.framework.panel.inspection"] [role=tree]'); const t = r?.innerText ?? ""; if (/\bID\b/.test(t) && !/Schema/i.test(t)) { T.sel = performance.now(); T.ev.push([T.sel, "INSPECTION-SHOWS-SELECTION"]); } } setTimeout(poll, 16); };
  poll();
});
try {
  console.log("boot", await x.boot(150000));
  await x.toSummary();
  if (process.env.LAT_NOART === "1") { await x.optionsLayout(); await x.page.waitForTimeout(1500); await x.toSummary(); }
  await x.page.waitForTimeout(1500);
  await x.hover(...app.nodeA.at, 1200);
  await x.page.evaluate(() => { __lat.ev = []; __lat.on = true; __lat.sel = 0; });
  await cdp.send("Profiler.start");
  await x.page.mouse.down(); await x.page.mouse.up();
  await x.page.waitForTimeout(6000);
  const prof = (await cdp.send("Profiler.stop")).profile; writeFileSync(`${out}${tag}.cpuprofile`, JSON.stringify(prof));
  const ev = await x.page.evaluate(() => __lat.ev);
  const t0 = ev.find(e => e[1] === "pointerdown")?.[0] ?? ev[0][0];
  const rows = ev.map(e => `${(e[0] - t0).toFixed(0).padStart(6)} ${e.slice(1).join(" ")}`);
  writeFileSync(`${out}${tag}.txt`, rows.join("\n"));
  console.log("events", rows.length, "sel at", rows.find(r => r.includes("INSPECTION-SHOWS")));
} catch (e) { console.log("ERR", e.stack.slice(0, 300)); } finally { await browser.close(); }
