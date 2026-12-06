import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS["3d"]; const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(300000);
await x.solved(300000);
const gumClip = a.gumClip;
const base = async () => { await x.toSummary(); const r = await x.pickAt(a.nodeA); if (!(await x.pressedTools()).includes("Transform")) await x.util("Transform"); await x.page.waitForTimeout(1500); await x.optionsLayout(); await x.stable(gumClip); return r; };
const t0 = Date.now();
for (const o of ["Move", "Move Planes", "Rotate", "Scale Axes", "Uniform Scale"]) {
  await base();
  const box = x.page.getByRole("checkbox", { name: o, exact: true }).first();
  const h0 = await x.stable(gumClip); await x.tap(box); const c1 = await x.changed(h0, gumClip, 15000);
  const off = !(await x.isOn(box)); const h1 = await x.stable(gumClip);
  await x.page.screenshot({ path: `${out}/shots/${o.replace(/ /g, "_")}-off.png`, clip: gumClip });
  await x.tap(box); const c2 = await x.changed(h1, gumClip, 15000); const on = await x.isOn(box); const h2 = await x.stable(gumClip);
  console.log(o, `off=${off} changed ${c1} imageChanged=${h0 !== h1} on=${on} ${c2} restored=${h0 === h2}`, ((Date.now() - t0) / 1000) | 0);
}
await browser.close();
