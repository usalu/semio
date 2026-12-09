/** 🔬 Inclusive CPU profile of one camera gesture. Usage: node cam-prof.mjs <outdir> <app> <wheel|drag> */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "viewer3d", what = "wheel"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
try {
  await x.boot(240000); await x.stable(x.app.modelClip, 6000, 150); await x.page.mouse.move(...x.app.wheel); await sleep(600);
  const cdp = await x.context.newCDPSession(x.page); await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 100 }); await cdp.send("Profiler.start");
  if (what === "wheel") await x.page.mouse.wheel(0, -500); else { await x.page.mouse.move(500, 600); await x.page.mouse.down(); await sleep(200); for (let i = 1; i <= 6; i++) { await x.page.mouse.move(500 + i * 15, 600); await sleep(100); } await x.page.mouse.up(); }
  await sleep(800); const { profile } = await cdp.send("Profiler.stop");
  const byId = new Map(profile.nodes.map(n => [n.id, n])), parent = new Map(); profile.nodes.forEach(n => (n.children ?? []).forEach(c => parent.set(c, n.id)));
  const incl = new Map(), dt = profile.timeDeltas;
  profile.samples.forEach((id, i) => { const seen = new Set(); for (let n = id; n; n = parent.get(n)) { const f = byId.get(n).callFrame, k = `${f.functionName || "(anon)"} ${decodeURIComponent(f.url.split("/").slice(-3).join("/"))}:${f.lineNumber}`; if (seen.has(k)) continue; seen.add(k); incl.set(k, (incl.get(k) ?? 0) + dt[i] / 1000); } });
  writeFileSync(`${out}/incl-${what}.txt`, [...incl].filter(([k]) => !/^\(idle\)/.test(k)).sort((a, b) => b[1] - a[1]).slice(0, 60).map(([k, v]) => `${v.toFixed(1).padStart(8)} ms ${k}`).join("\n"));
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
