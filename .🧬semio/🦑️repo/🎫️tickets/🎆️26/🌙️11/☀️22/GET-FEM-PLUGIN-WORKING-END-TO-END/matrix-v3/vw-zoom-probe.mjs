/** 🔬 Viewer wheel zoom probe: wheel event stream and spread over time. Usage: node vw-zoom-probe.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["viewer3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
await x.page.evaluate(() => { window.__w = []; window.addEventListener("wheel", e => window.__w.push([e.deltaY, e.deltaMode, e.defaultPrevented, e.target.tagName]), true); });
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
const sp = async l => { await x.page.screenshot({ path: `${out}/shots/${l.replace("+","_")}.png` }); const s = await x.structure(); note(`${l} n=${s.n} rms=${s.rms?.toFixed(1)} c=${s.cx?.toFixed(0)},${s.cy?.toFixed(0)}`); };
await x.stable(x.app.modelClip, 6000, 150); await sp("start"); await x.page.mouse.move(...x.app.wheel);
for (const [dy, lbl] of [[-500, "in"], [500, "out"], [-500, "in2"], [500, "out2"]]) { await x.page.mouse.wheel(0, dy); for (const w of [700]) { await sleep(w); await sp(`${lbl}+${w}`); } note(JSON.stringify(await x.page.evaluate(() => window.__w.splice(0)))); }
await browser.close();
