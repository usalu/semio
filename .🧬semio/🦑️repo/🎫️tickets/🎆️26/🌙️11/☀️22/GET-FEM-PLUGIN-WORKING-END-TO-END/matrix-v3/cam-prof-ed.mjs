/** 🔬 Inclusive and self CPU profile of one editor drag gesture plus its aftermath. Usage: node cam-prof-ed.mjs <outdir> <3d|2d> [settleMs] */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "3d", settle = "2500"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key], x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
try {
  await x.boot(300000); await sleep(1500);
  const from = [a.empty[0] - 100, a.empty[1] + 250];
  const cdp = await x.context.newCDPSession(x.page); await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 200 }); await cdp.send("Profiler.start");
  await x.gesture(from, [120, 0], { button: "left", n: 8, dt: 100 });
  await sleep(Number(settle)); const { profile } = await cdp.send("Profiler.stop");
  const byId = new Map(profile.nodes.map(n => [n.id, n])), parent = new Map(); profile.nodes.forEach(n => (n.children ?? []).forEach(c => parent.set(c, n.id)));
  const incl = new Map(), self = new Map(), dt = profile.timeDeltas;
  const key2 = f => `${f.functionName || "(anon)"} ${decodeURIComponent(f.url.split("/").slice(-3).join("/")).split("?")[0]}:${f.lineNumber}`;
  profile.samples.forEach((id, i) => { const s = key2(byId.get(id).callFrame); self.set(s, (self.get(s) ?? 0) + dt[i] / 1000); const seen = new Set(); for (let n = id; n; n = parent.get(n)) { const k = key2(byId.get(n).callFrame); if (seen.has(k)) continue; seen.add(k); incl.set(k, (incl.get(k) ?? 0) + dt[i] / 1000); } });
  const fmt = m => [...m].filter(([k]) => !/^\(idle\)|^\(program\)|^\(root\)/.test(k)).sort((p, q) => q[1] - p[1]).slice(0, 70).map(([k, v]) => `${v.toFixed(1).padStart(8)} ms ${k}`).join("\n");
  writeFileSync(`${out}/incl.txt`, fmt(incl)); writeFileSync(`${out}/self.txt`, fmt(self));
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
