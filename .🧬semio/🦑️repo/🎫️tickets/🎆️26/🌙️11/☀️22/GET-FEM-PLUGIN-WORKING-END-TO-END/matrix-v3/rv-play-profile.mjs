/** 🔬 CPU profile of one unfocused vs one focused step-forward click. Usage: node rv-play-profile.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const RC = x.app.resultsClip; const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const btn = id => x.page.locator(`[id$="-play-results.transport.${id}"]`).first();
const cdp = await x.page.context().newCDPSession(x.page);
await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 1000 });
const profile = async (label, act) => {
  await cdp.send("Profiler.start"); const h0 = await x.hash(RC); const t0 = Date.now(); await act(); let ms = -1;
  for (let i = 0; i < 100; i++) { await sleep(50); if ((await x.hash(RC)) !== h0) { ms = Date.now() - t0; break; } }
  await sleep(500); const { profile } = await cdp.send("Profiler.stop");
  const self = new Map(); const dt = profile.timeDeltas; const byId = new Map(profile.nodes.map(n => [n.id, n]));
  profile.samples.forEach((id, i) => { const n = byId.get(id); const k = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-2).join("/")}:${n.callFrame.lineNumber}`; self.set(k, (self.get(k) ?? 0) + (dt[i] ?? 0) / 1000); });
  note(`${label}: landed ${ms} ms; top self-time (ms):`); [...self.entries()].sort((a, b) => b[1] - a[1]).slice(0, 14).forEach(([k, v]) => console.log(`   ${v.toFixed(0).padStart(6)} ${k.slice(0, 150)}`));
};
await sleep(1500); await profile("unfocused step-forward", () => btn("forward").click());
await sleep(1500); await profile("unfocused step-forward 2", () => btn("forward").click());
await x.page.mouse.click(...x.app.resultsHover); await sleep(2500);
await profile("focused step-forward", () => btn("forward").click());
await sleep(1500); await profile("focused step-forward 2", () => btn("forward").click());
await browser.close();
