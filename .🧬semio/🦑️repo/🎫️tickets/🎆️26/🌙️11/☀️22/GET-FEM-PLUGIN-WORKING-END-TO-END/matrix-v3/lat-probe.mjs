import { chromium } from "playwright";
import { writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url)); mkdirSync(out, { recursive: true });
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
await x.page.addInitScript(() => {
  const T = globalThis.__lat = { ev: [], t0: 0 };
  const now = () => performance.now();
  const W = Worker.prototype.postMessage;
  const wk = new WeakSet();
  const hook = w => { if (wk.has(w)) return; wk.add(w); w.addEventListener("message", e => T.ev.push([now(), "w<-", String(e.data?.kind ?? e.data?.type ?? typeof e.data).slice(0, 40), (e.data?.kind==="result"||e.data?.type==="result")?JSON.stringify(e.data, (k, v) => v instanceof Uint8Array || ArrayBuffer.isView(v) ? `u8[${v.length}]` : typeof v === "bigint" ? String(v) : v)?.slice(0, 400):""])); };
  Worker.prototype.postMessage = function (m, ...a) { hook(this); T.ev.push([now(), "->w", String(m?.kind ?? m?.type ?? typeof m).slice(0, 40), JSON.stringify(m, (k, v) => v instanceof Uint8Array || ArrayBuffer.isView(v) ? `u8[${v.length}]` : typeof v === "bigint" ? String(v) : v)?.slice(0, 300)]); return Reflect.apply(W, this, [m, ...a]); };
  for (const t of ["pointerdown", "pointerup", "click"]) addEventListener(t, () => T.ev.push([now(), t]), true);
  new PerformanceObserver(l => { for (const e of l.getEntries()) T.ev.push([e.startTime, "longtask", Math.round(e.duration)]); }).observe({ entryTypes: ["longtask"] });
  const raf = () => { T.ev.push([now(), "raf"]); };
  const mo = () => { const insp = document.querySelector('[id="framework.panelTab.framework.panel.inspection"]'); };
  globalThis.__latMark = s => T.ev.push([now(), "mark", s]);
  new MutationObserver(() => { const t = document.body.innerText; if (/\d+ SELECTED|SELECTED/i.test(t) && !T.sel) { T.sel = now(); T.ev.push([T.sel, "inspection-selected"]); } }).observe(document.documentElement, { subtree: true, childList: true, characterData: true });
});
globalThis.__x=0; const log = (...a) => console.log(...a);
try {
  log("boot", await x.boot(240000));
  await x.toSummary();
  const cdp = await x.context.newCDPSession(x.page); await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 500 });
  const prof = async (name, fn) => { await cdp.send("Profiler.start"); await fn(); const { profile } = await cdp.send("Profiler.stop"); const self = new Map(); const dt = profile.timeDeltas; const byId = new Map(profile.nodes.map(n => [n.id, n])); profile.samples.forEach((id, i) => { const n = byId.get(id); const k = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-2).join("/")}:${n.callFrame.lineNumber}`; self.set(k, (self.get(k) ?? 0) + dt[i] / 1000); }); writeFileSync(`${out}prof-${name}.txt`, [...self].sort((a, b) => b[1] - a[1]).slice(0, 40).map(([k, v]) => `${v.toFixed(0).padStart(7)} ms ${k}`).join("\n")); };
  await prof("idle", () => x.page.waitForTimeout(2000));
  for (let i = 0; i < 2; i++) {
    await x.page.evaluate(() => { __lat.ev = []; __lat.sel = 0; });
    const mark = x.mark();
    let A; await prof("pick"+i, async () => { A = await x.pickAt(i ? app.nodeB : app.nodeA, { differs: true }); });
    log("pick", JSON.stringify(A));
    await x.page.waitForTimeout(500);
    const ev = await x.page.evaluate(() => __lat.ev);
    const t0 = ev.find(e => e[1] === "pointerdown")?.[0] ?? ev[0]?.[0];
    const rows = ev.filter(e => e[1] !== "raf").map(e => `${(e[0] - t0).toFixed(0).padStart(6)} ${e.slice(1).join(" ")}`);
    writeFileSync(`${out}pick${i}.txt`, rows.join("\n") + "\n" + x.logs.slice(mark).map(l => `${l.t - x.logs[mark]?.t} ${l.type} ${l.text}`).join("\n"));
    log(rows.length, "events");
    if (!i) await x.toSummary();
  }
} catch (e) { log("ERR", e.stack); } finally { await browser.close(); }
