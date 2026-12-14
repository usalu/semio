/** 🌳 Top-down CPU tree of one camera gesture. Usage: node cam-tree.mjs <outdir> <app> <wheel|drag> <minMs> */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "viewer3d", what = "wheel", min = "4"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
try {
  await x.boot(240000); await x.stable(x.app.modelClip, 6000, 150); await x.page.mouse.move(...x.app.wheel); await sleep(600);
  const cdp = await x.context.newCDPSession(x.page); await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 100 }); await cdp.send("Profiler.start");
  if (what === "wheel") await x.page.mouse.wheel(0, -500); else { await x.page.mouse.move(500, 600); await x.page.mouse.down(); await sleep(200); for (let i = 1; i <= 6; i++) { await x.page.mouse.move(500 + i * 15, 600); await sleep(100); } await x.page.mouse.up(); }
  await sleep(1200); const { profile } = await cdp.send("Profiler.stop");
  const byId = new Map(profile.nodes.map(n => [n.id, n])), self = new Map(), dt = profile.timeDeltas, memo = new Map();
  profile.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + dt[i] / 1000));
  const total = id => { if (memo.has(id)) return memo.get(id); const n = byId.get(id), v = (self.get(id) ?? 0) + (n.children ?? []).reduce((s, c) => s + total(c), 0); memo.set(id, v); return v; };
  const lines = []; const walk = (id, d) => { if (d > 80) return; const n = byId.get(id), t = total(id); if (t < Number(min)) return; const f = n.callFrame; if (!/idle|program|root/.test(f.functionName) || d === 0) lines.push(`${" ".repeat(d)}${t.toFixed(1)} ${f.functionName || "(anon)"} ${decodeURIComponent(f.url.split("/").slice(-3).join("/"))}:${f.lineNumber + 1}`); for (const c of [...(n.children ?? [])].sort((a, b) => total(b) - total(a))) walk(c, d + 1); };
  walk(profile.nodes[0].id, 0); writeFileSync(`${out}/tree-${what}.txt`, lines.join("\n"));
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
