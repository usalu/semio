/** 🔬 Drag gestures with long-animation-frame detail: which app scripts block a frame. Usage: node cam-loaf.mjs <outdir> <viewer2d|viewer3d|3d|2d> [rounds] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const [out, key = "viewer3d", rounds = "3"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key], x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  globalThis.__loaf = [];
  new PerformanceObserver(l => { for (const e of l.getEntries()) globalThis.__loaf.push({ t: Math.round(e.startTime), d: Math.round(e.duration), render: Math.round(e.renderStart ? e.renderStart - e.startTime : 0), block: Math.round(e.blockingDuration), scripts: e.scripts.map(s => `${s.invokerType}:${s.sourceFunctionName || s.invoker}@${decodeURIComponent((s.sourceURL || "").split("/").slice(-3).join("/")).split("?")[0] + ":" + s.sourceCharPosition} ${Math.round(s.duration)}`) }); }).observe({ type: "long-animation-frame", buffered: true });
});
await x.boot(300000);
const from = a.kind === "editor" ? [a.empty[0] - 100, a.empty[1] + 250] : [500, 600];
for (const [button, v] of [["left", [120, 0]]]) for (let i = 0; i < Number(rounds); i++) {
  await x.page.evaluate(() => { globalThis.__loaf.length = 0; });
  const m = await x.gesture(from, v, { button, n: 8, dt: 100 });
  const loaf = await x.page.evaluate(() => globalThis.__loaf);
  console.log(button, i, JSON.stringify(m.smooth), "loaf", JSON.stringify(loaf.filter(e => e.scripts.length)).slice(0, 3000));
}
await browser.close();
