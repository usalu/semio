/** ⏱️ Camera latency probe: in-page event → worker → raf timeline for wheel and drag. Usage: node cam-lat.mjs <outdir> <app> */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "viewer3d"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  const T = globalThis.__cl = { ev: [] }, now = () => performance.now(), ser = m => { try { return JSON.stringify(m, (k, v) => ArrayBuffer.isView(v) ? `u8[${v.length}]` : typeof v === "bigint" ? String(v) : v)?.slice(0, 160); } catch { return "?"; } };
  const W = Worker.prototype.postMessage, wk = new WeakSet();
  const hook = w => { if (wk.has(w)) return; wk.add(w); w.addEventListener("message", e => T.ev.push([now(), "w<-", ser(e.data)])); };
  Worker.prototype.postMessage = function (m, ...a) { hook(this); T.ev.push([now(), "->w", ser(m)]); return Reflect.apply(W, this, [m, ...a]); };
  for (const t of ["wheel", "pointerdown", "pointermove", "pointerup"]) addEventListener(t, e => T.ev.push([now(), t, `ts=${e.timeStamp.toFixed(1)} tgt=${e.target?.tagName}`]), true);
  const rAF = window.requestAnimationFrame.bind(window); window.requestAnimationFrame = cb => rAF(t => { const s = now(); cb(t); const d = now() - s; if (d > 0.5) T.ev.push([s, "raf-cb", d.toFixed(1)]); });
  new PerformanceObserver(l => { for (const e of l.getEntries()) T.ev.push([e.startTime, "longtask", Math.round(e.duration)]); }).observe({ entryTypes: ["longtask"] });
  const loop = t => { T.ev.push([now(), "vsync"]); rAF(loop); }; rAF(loop);
  globalThis.__mark = s => T.ev.push([now(), "mark", s]);
});
try {
  await x.boot(240000); await x.stable(x.app.modelClip, 6000, 150); await x.page.mouse.move(...x.app.wheel); await sleep(500);
  const cdp = await x.context.newCDPSession(x.page); await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 200 });
  const prof = async (name, fn) => { await cdp.send("Profiler.start"); await fn(); const { profile } = await cdp.send("Profiler.stop"); const self = new Map(), dt = profile.timeDeltas, byId = new Map(profile.nodes.map(n => [n.id, n])); profile.samples.forEach((id, i) => { const n = byId.get(id), k = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-2).join("/")}:${n.callFrame.lineNumber}`; self.set(k, (self.get(k) ?? 0) + dt[i] / 1000); }); writeFileSync(`${out}/prof-${name}.txt`, [...self].sort((a, b) => b[1] - a[1]).slice(0, 30).map(([k, v]) => `${v.toFixed(0).padStart(7)} ms ${k}`).join("\n")); };
  const dump = async name => { const ev = await x.page.evaluate(() => { const e = __cl.ev; __cl.ev = []; return e; }); const t0 = ev.find(e => ["wheel", "pointerdown", "pointermove"].includes(e[1]))?.[0] ?? ev[0]?.[0]; writeFileSync(`${out}/${name}.txt`, ev.filter(e => e[0] >= t0 - 5).map(e => `${(e[0] - t0).toFixed(1).padStart(8)} ${e.slice(1).join(" ")}`).join("\n")); };
  await x.page.evaluate(() => { __cl.ev = []; });
  await prof("wheel", async () => { await x.page.mouse.wheel(0, -500); await sleep(1200); }); await dump("wheel");
  await x.page.evaluate(() => { __cl.ev = []; });
  await prof("drag", async () => { await x.page.mouse.move(500, 600); await x.page.mouse.down(); await sleep(100); await x.page.evaluate(() => __cl.ev = []); for (let i = 1; i <= 8; i++) { await x.page.mouse.move(500 + i * 15, 600); await sleep(100); } await x.page.mouse.up(); await sleep(500); }); await dump("drag");
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
