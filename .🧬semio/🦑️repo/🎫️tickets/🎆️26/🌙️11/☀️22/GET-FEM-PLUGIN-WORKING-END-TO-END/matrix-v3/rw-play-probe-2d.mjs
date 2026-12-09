/** 🔬 Play toggle probe: click Play, sample caption/pressed/image for 6 s, click again, sample, then Space. Usage: node rw-play-probe.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["2d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
const RC = x.app.resultsClip; const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const play = () => x.page.locator('[id$="-play-results.transport.play"]').first();
const snap = async l => note(`${l} pressed=${await play().getAttribute("aria-pressed")} cap="${await x.caption()}" hash=${await x.hash(RC)}`);
note(await play().evaluate(e => e.outerHTML.slice(0, 500))); await snap("base");
await play().click(); for (let i = 0; i < 8; i++) { await sleep(700); await snap("playing?"); }
await play().click(); for (let i = 0; i < 4; i++) { await sleep(700); await snap("paused?"); }
await x.page.evaluate(() => document.activeElement?.blur?.()); await x.page.mouse.move(...x.app.resultsHover); await sleep(500); await x.page.keyboard.press("Space");
for (let i = 0; i < 5; i++) { await sleep(700); await snap("space"); }
await browser.close();
