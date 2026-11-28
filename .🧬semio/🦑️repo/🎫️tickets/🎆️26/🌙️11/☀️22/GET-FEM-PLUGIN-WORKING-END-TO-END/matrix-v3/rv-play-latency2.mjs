/** 🔬 Play latency variants: unfocused step-forward vs unfocused play vs focused (live) play. Usage: node rv-play-latency2.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const RC = x.app.resultsClip; const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const btn = id => x.page.locator(`[id$="-play-results.transport.${id}"]`).first();
const land = async (label, act) => { const h0 = await x.hash(RC); const t0 = Date.now(); await act(); let ms = -1; for (let i = 0; i < 100; i++) { await sleep(50); if ((await x.hash(RC)) !== h0) { ms = Date.now() - t0; break; } } note(`${label}: image changed after ${ms} ms`); };
for (let i = 0; i < 3; i++) { await land("unfocused step-forward", () => btn("forward").click()); await sleep(1000); }
await land("unfocused play", () => btn("play").click()); await sleep(2500); await btn("play").click(); await sleep(3000);
await x.page.mouse.click(...x.app.resultsHover); await sleep(2500);
note("play after clicking the Results window: aria-pressed=" + await btn("play").getAttribute("aria-pressed") + " label=" + await btn("play").getAttribute("aria-label"));
await land("focused play", () => btn("play").click()); await sleep(2500); await btn("play").click(); await sleep(2000);
await land("focused step-forward", () => btn("forward").click());
await browser.close();
