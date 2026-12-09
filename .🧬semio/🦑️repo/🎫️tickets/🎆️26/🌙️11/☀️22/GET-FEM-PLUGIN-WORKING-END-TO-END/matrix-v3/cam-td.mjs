/** 🔍 Reads the debug log array `__td` after one wheel in an editor. Usage: node cam-td.mjs <outdir> <app> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "3d"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
try {
  await x.boot(300000); await x.solved(60000).catch(() => {}); await x.stable(x.app.modelClip, 8000, 150); await sleep(3000);
  await x.page.mouse.move(...x.app.wheel); await sleep(300); await x.page.evaluate(() => { globalThis.__td = []; });
  await x.page.mouse.wheel(0, -300); await sleep(4000);
  const td = await x.page.evaluate(() => globalThis.__td); const c = new Map(); for (const t of td) c.set(t, (c.get(t) ?? 0) + 1);
  console.log("rows changed", td.length); for (const [k, v] of [...c].sort((a, b) => b[1] - a[1]).slice(0, 12)) console.log(v, k);
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
