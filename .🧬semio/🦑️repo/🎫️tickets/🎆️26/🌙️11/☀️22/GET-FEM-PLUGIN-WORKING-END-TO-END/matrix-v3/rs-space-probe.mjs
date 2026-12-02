/** 🔬 Space chord probe with frame hashes, 2D or 3D. Usage: node rs-space-probe.mjs <outdir> [2d|3d] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[process.argv[3] ?? "2d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
await x.page.evaluate(()=>{window.__kd=[];document.addEventListener("keydown",e=>window.__kd.push({k:e.key,prevented:e.defaultPrevented,t:e.target?.tagName+"."+(e.target?.className||"").toString().slice(0,40)}));});
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
const form = () => x.page.evaluate(() => [...document.querySelectorAll("*")].filter(e => e.children.length === 0 && /Result Animation|Ergebnisanimation/.test(e.textContent ?? "")).map(e => e.tagName + ":" + e.textContent.trim().slice(0, 60)).slice(0, 5).join(" | "));
note(`base cap="${await x.caption()}" form=${await form()}`);
await x.page.evaluate(() => document.activeElement?.blur?.()); await x.page.mouse.move(...x.app.resultsHover); await sleep(500);
await x.page.keyboard.press("Space");
for (let i = 0; i < 6; i++) { await sleep(1000); note(`space1 cap="${await x.caption()}" hash=${await x.hash(x.app.resultsClip)} form=${await form()}`); }
await x.page.keyboard.press("Space");
for (let i = 0; i < 4; i++) { await sleep(1000); note(`space2 cap="${await x.caption()}" hash=${await x.hash(x.app.resultsClip)} form=${await form()}`); }
note("keydowns "+JSON.stringify(await x.page.evaluate(()=>window.__kd)));
await x.page.screenshot({ path: `${out}/shots/space.png` });
await browser.close();
