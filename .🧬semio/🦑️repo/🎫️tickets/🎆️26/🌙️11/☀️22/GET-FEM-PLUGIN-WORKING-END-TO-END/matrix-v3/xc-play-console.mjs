/** Console trace around the Play toggle presses (2D). Usage: node xc-play-console.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["2d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
await x.panel("Results", true);
const play = () => x.page.locator('[id$="-play-results.transport.play"]').first();
const mark = x.mark(); const T0 = Date.now();
await play().click(); await sleep(3000); const m1 = x.logs.length;
console.log("pressed after play", await play().getAttribute("aria-pressed"), "state", await play().getAttribute("data-state"));
await play().click(); await sleep(3000);
console.log("pressed after 2nd", await play().getAttribute("aria-pressed"));
for (const l of x.logs.slice(mark)) console.log(l.type ?? "", String(l.text).slice(0, 260));
await browser.close();
