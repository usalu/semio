/** ⏱️ Camera first-frame latency and frame cadence of one app, in page (no screenshot timing). Usage: node cam-measure.mjs <outdir> <app> [rounds] */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key, rounds = "3"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
const rows = [], a = x.app, clip = a.modelClip, r1 = v => Math.round(v * 10) / 10;
try {
  await x.boot(300000); await x.solved(60000).catch(() => {}); await x.stable(clip, 8000, 150); await x.page.mouse.move(...a.wheel); await sleep(500);
  for (let i = 0; i < Number(rounds); i++) {
    const w = await x.wheelZoom(-300, clip); rows.push({ kind: "wheel", i, ...w.cam && { submit: r1(w.cam.submitMs), frame: r1(w.cam.frameMs) }, changed: w.changed });
    await x.stable(clip, 6000, 150); await x.wheelZoom(300, clip); await x.stable(clip, 6000, 150);
  }
  const [px, py] = a.dim === 3 ? [a.empty?.[0] ?? 700, 600] : [a.empty?.[0] ?? 500, a.empty?.[1] ?? 500];
  for (const button of ["middle", "left"]) for (let i = 0; i < Number(rounds); i++) {
    const from = [px - 100, py], to = [px + 20, py + (a.dim === 2 ? 40 : 0)];
    await x.drag(...from, ...to, { n: 8, dt: 60, button, hover: 300, fx: clip });
    rows.push({ kind: `drag-${button}`, i, ...x.dragCam && { submit: r1(x.dragCam.submitMs), frame: r1(x.dragCam.frameMs) }, smooth: x.dragSmooth && Object.fromEntries(Object.entries(x.dragSmooth).map(([k, v]) => [k, r1(v)])) });
    await x.drag(...to, ...from, { n: 8, dt: 60, button, hover: 100 }); await x.stable(clip, 6000, 150);
  }
} catch (e) { rows.push({ error: String(e.stack ?? e).slice(0, 400) }); } finally { await browser.close(); }
writeFileSync(`${out}/measure.json`, JSON.stringify(rows, null, 1)); for (const r of rows) console.log(JSON.stringify(r));
