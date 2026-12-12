import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { activateGuestTrace, writeGuestTrace } from "./guest-trace.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/tp/", import.meta.url));
const app = { ...APPS[process.env.LAT_APP ?? "3d"] }; if (process.env.LAT_URL) app.url = process.env.LAT_URL;
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init(); 
const tag = process.argv[2] ?? "click";
const cdp = await x.context.newCDPSession(x.page);
await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 200 });
await x.page.addInitScript(() => {
  globalThis.__latShape = true; const T = globalThis.__lat = { ev: [], on: false, sel: 0, base: "" };
  const W = Worker.prototype.postMessage; const wk = new WeakSet(); const post = new Map();
  Worker.prototype.postMessage = function (m, ...a) {
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; if (T.on && d?.kind === "result") { const t = d.timings ?? {}; const p = post.get(d.requestId); T.ev.push([performance.now(), "R", d.requestId, p ?? "", "guest=" + ((t.guestLeftAtEpochMs - t.guestEnteredAtEpochMs) || 0).toFixed(0), "wrk=" + ((t.repliedAtEpochMs - t.receivedAtEpochMs) || 0).toFixed(0), "queue=" + ((t.receivedAtEpochMs - t.postedAtEpochMs) || 0).toFixed(0), "polls=" + t.drivePolls, "stop=" + t.driveStopped, "patches=" + t.patches, "status=" + t.status, "spent=" + JSON.stringify(d.value?.retainedReceipt?.spent ?? null, (k, v) => typeof v === "bigint" ? String(v) : v).slice(0, 230), "keys=" + Object.keys(d.value ?? {}).join("/"), "ui=" + JSON.stringify((d.value?.uiPatches ?? []).map(p => [p.surface ?? p.surfaceId ?? p.surface_id ?? Object.keys(p).slice(0, 3).join("/"), JSON.stringify(p).length])).slice(0, 200)]); } }); }
    if (T.on && m?.kind) { const ev = m.events?.[0]; const s = m.kind + ":" + (ev?.kind ?? "") + ":" + (ev?.payload?.surface?.surface ?? ev?.payload?.job ?? ""); post.set(m.requestId, s); T.ev.push([performance.now(), "T", m.requestId, s]); if (globalThis.__latShape) { const sh = (o, d) => o === null || typeof o !== "object" ? (typeof o === "bigint" ? "b" + o : typeof o === "string" ? JSON.stringify(o.slice(0, 40)) : String(o)) : ArrayBuffer.isView(o) || o instanceof ArrayBuffer ? "bytes" + (o.byteLength) : Array.isArray(o) ? "[" + o.length + (d > 0 && o.length ? ":" + sh(o[0], d - 1) : "") + "]" : "{" + Object.entries(o).map(([k, v]) => k + "=" + (d > 0 ? sh(v, d - 1) : "…")).join(",") + "}"; T.ev.push([performance.now(), "SHAPE", m.requestId, sh(m, 4).slice(0, 120)]); if (m.commandPage) T.ev.push([performance.now(), "STACK", m.requestId, "kind=" + m.commandPage.cursor.kind, new Error().stack.split("\n").slice(2, 40).map(l => l.trim().replace(/^at /, "").replace(/\(?https?:\/\/[^/]+\//, "(").replace(/\?v=\w+/, "")).join(" < ")]); } }
    return Reflect.apply(W, this, [m, ...a]);
  };
  for (const t of ["pointerdown", "pointerup"]) addEventListener(t, () => T.ev.push([performance.now(), t]), true);
  new PerformanceObserver(l => { for (const e of l.getEntries()) if (T.on) T.ev.push([e.startTime, "longtask", Math.round(e.duration)]); }).observe({ entryTypes: ["longtask"] });
  try { new PerformanceObserver(l => { for (const e of l.getEntries()) if (T.on) T.ev.push([e.startTime, "LOAF", Math.round(e.duration), "block=" + Math.round(e.blockingDuration), "render=" + Math.round(e.renderStart ? e.startTime + e.duration - e.renderStart : 0), "style=" + Math.round(e.styleAndLayoutStart ? e.startTime + e.duration - e.styleAndLayoutStart : 0), (e.scripts ?? []).map(sc => Math.round(sc.duration) + ":" + (sc.sourceFunctionName || sc.invoker) + "@" + (sc.sourceURL.split("/").pop().slice(0, 30))).join(" ")]); }).observe({ type: "long-animation-frame", buffered: false }); } catch {}
  let lastI = ""; new MutationObserver(() => { if (!T.on) return; const r = document.querySelector('[id="framework.panelTab.framework.panel.inspection"] [role=tree]'); const t = r?.innerText ?? ""; if (t !== lastI) { lastI = t; T.ev.push([performance.now(), "INSP-TEXT", t.length, t.replace(/\s+/g, " ").slice(0, 50)]); } }).observe(document, { subtree: true, childList: true, characterData: true });
  const selSet = () => [...document.querySelectorAll("[role=treeitem][aria-selected=true]")].map(e => e.id).sort().join("|");
  const poll = () => { if (T.on && !T.eff && selSet() !== T.baseSet) { T.eff = performance.now(); T.ev.push([T.eff, "ROW-SELECTED"]); } if (T.on && !T.sel) { const r = document.querySelector('[id="framework.panelTab.framework.panel.inspection"] [role=tree]'); const t = r?.innerText ?? ""; if (/\bID\b/.test(t) && !/Schema/i.test(t) && t !== T.base) { T.sel = performance.now(); T.ev.push([T.sel, "INSPECTION-SHOWS-SELECTION"]); } } setTimeout(poll, 16); };
  poll();
});
try {
  console.log("boot", await x.boot(150000));
  await x.toSummary();
  if (process.env.LAT_NOART === "1") { await x.optionsLayout(); await x.page.waitForTimeout(1500); await x.toSummary(); }
  await x.page.waitForTimeout(1500);
  await x.panel("Artifact", true); await x.expandGroup("Load Cases"); await x.openCases(); await x.expandGroup("Nodes");
  const picks = [["A", app.rows.loadCase], ["B", app.rows.node], ["A", app.rows.loadCase], ["B", app.rows.node]];
  for (const [i, [nm, at]] of picks.entries()) {
    const row = await x.findRow(at); await row.scrollIntoViewIfNeeded(); await x.page.waitForTimeout(1500);
    await x.page.evaluate(() => { __lat.ev = []; __lat.on = true; __lat.sel = 0; __lat.t0 = performance.now(); __lat.eff = 0; __lat.baseSet = [...document.querySelectorAll("[role=treeitem][aria-selected=true]")].map(e => e.id).sort().join("|"); __lat.base = document.querySelector('[id="framework.panelTab.framework.panel.inspection"] [role=tree]')?.innerText ?? ""; });
    await cdp.send("Profiler.start");
    await x.page.evaluate(() => window.__fx.arm({ sel: { op: "picked" } })); await row.click();
    await x.page.waitForTimeout(4000);
    const prof = (await cdp.send("Profiler.stop")).profile; writeFileSync(`${out}${tag}-${i}${nm}.cpuprofile`, JSON.stringify(prof));
    const ev = await x.page.evaluate(() => { __lat.on = false; const hs = performance.getEntriesByType("measure").filter(m => m.name.startsWith("semio.hop.") && m.startTime >= __lat.t0).map(m => [m.startTime, "HOP", m.name.slice(10), Math.round(m.duration * 10) / 10, JSON.stringify(m.detail ?? {}).slice(0, 140)]); performance.clearMeasures(); return [...__lat.ev, ...hs]; });
    const t0 = ev.find(e => e[1] === "pointerdown")?.[0] ?? ev[0][0];
    const rows = ev.sort((a, b) => a[0] - b[0]).map(e => `${(e[0] - t0).toFixed(0).padStart(6)} ${e.slice(1).join(" ")}`);
    writeFileSync(`${out}${tag}-${i}${nm}.txt`, rows.join("\n"));
    const fx = await x.page.evaluate(() => window.__fx.read()); console.log("pick", i, nm, "sel at", rows.find(r => r.includes("INSPECTION-SHOWS")), "fx", Math.round(fx?.ms ?? -1), fx?.fired);
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 300)); } finally { await browser.close(); }
