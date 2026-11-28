/** 🔬 Space toggle probe: hover Results window, press Space once, sample caption for 15 s, press Space again, sample 10 s. Usage: node rw-space-probe.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
const RC = x.app.resultsClip; const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const snap = async l => note(`${l} cap="${await x.caption()}" hash=${await x.hash(RC)}`);
await x.page.evaluate(() => document.activeElement?.blur?.()); await x.page.mouse.move(...x.app.resultsHover); await sleep(500);
await x.winButtons("Results").getByRole("button", { name: "Focus", exact: true }).click({ timeout: 8000 }); await sleep(3000); note("focused results; play buttons: " + await x.page.getByRole("button", { name: /^Play/ }).evaluateAll(es => es.map(e => e.getAttribute("aria-label") + "/" + e.getAttribute("aria-pressed")).join(","))); await x.page.evaluate(() => document.activeElement?.blur?.()); await x.page.mouse.move(800, 500); await sleep(500); note("active=" + await x.page.evaluate(() => document.activeElement?.tagName)); await x.page.keyboard.press("Space");
for (let i = 0; i < 8; i++) { await sleep(1000); await snap("space1"); }
await x.page.keyboard.press("Space");
for (let i = 0; i < 6; i++) { await sleep(1000); await snap("space2"); }
await browser.close();
