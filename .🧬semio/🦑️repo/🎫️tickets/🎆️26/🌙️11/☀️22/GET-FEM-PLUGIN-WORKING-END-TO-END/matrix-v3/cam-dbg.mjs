/** 🔍 Prints console lines matching a pattern around one wheel and one drag. Usage: node cam-dbg.mjs <outdir> <app> <pattern> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "viewer3d", pat = "camdbg"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
try {
  await x.boot(240000); await x.stable(x.app.modelClip, 6000, 150); await x.page.mouse.move(...x.app.wheel); await sleep(600);
  const mark = x.mark(); await x.page.mouse.wheel(0, -500); await sleep(800);
  console.log("--- wheel"); for (const l of x.logs.slice(mark).filter(l => l.text.includes(pat))) console.log(l.text.slice(0, 300));
  const m2 = x.mark(); await x.page.mouse.move(500, 600); await x.page.mouse.down(); await sleep(200); for (let i = 1; i <= 4; i++) { await x.page.mouse.move(500 + i * 15, 600); await sleep(100); } await x.page.mouse.up(); await sleep(800);
  console.log("--- drag"); for (const l of x.logs.slice(m2).filter(l => l.text.includes(pat))) console.log(l.text.slice(0, 300));
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
