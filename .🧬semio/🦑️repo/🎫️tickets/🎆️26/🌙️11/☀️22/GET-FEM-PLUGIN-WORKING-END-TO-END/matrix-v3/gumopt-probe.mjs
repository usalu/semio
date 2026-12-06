import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS["3d"]; const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(300000);
await x.solved(300000);
await x.toSummary(); const r = await x.pickAt(a.nodeA); console.log("pick", JSON.stringify(r));
if (!(await x.pressedTools()).includes("Transform")) await x.util("Transform");
await sleep(1500); await x.optionsLayout(); await x.stable(a.gumClip);
const sel = async tag => { const j = await x.page.evaluate(() => [...document.querySelectorAll("[data-selection-json]")].map(e => e.getAttribute("data-selection-json"))); console.log(tag, JSON.stringify(j.map(s => { try { const o = JSON.parse(s); return { gc: o.gumballConfig, ga: o.gumballActive, tm: o.transformMode }; } catch { return s?.slice(0, 80); } }))); };
const shot = async n => { await x.page.screenshot({ path: `${out}/shots/${n}.png`, clip: a.gumClip }); };
await sel("start"); await shot("0-start"); const h0 = await x.hash(a.gumClip);
for (const o of ["Rotate", "Scale Axes", "Uniform Scale"]) {
  const box = x.page.getByRole("checkbox", { name: o, exact: true }).first();
  await x.tap(box); await sleep(4000); await x.stable(a.gumClip); await sel(`off ${o}`); await shot(`off-${o}`.replace(/ /g, "_"));
  console.log(o, "hash", await x.hash(a.gumClip), "vs", h0);
  await x.tap(box); await sleep(4000); await x.stable(a.gumClip); await sel(`on ${o}`);
}
writeFileSync(`${out}/console.json`, JSON.stringify(x.logs.filter(l => l.type !== "debug").slice(-60), null, 1));
await browser.close();
