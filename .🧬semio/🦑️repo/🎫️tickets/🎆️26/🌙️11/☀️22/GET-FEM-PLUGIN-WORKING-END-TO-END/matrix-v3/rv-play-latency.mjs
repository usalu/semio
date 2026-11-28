/** 🔬 Play latency: click the (unfocused-panel) Play button, log time to first image change; log console lines carrying timing. Usage: node rv-play-latency.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const RC = x.app.resultsClip; const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
x.page.on("console", m => { const t = m.text(); if (/dispatch|action|focus|window|tick|slow|ms/i.test(t)) note("console: " + t.slice(0, 200)); });
await x.panel("Results", true);
const play = () => x.page.locator('[id$="-play-results.transport.play"]').first();
note("play html " + (await play().evaluate(e => e.outerHTML.slice(0, 300))));
for (let round = 0; round < 3; round++) {
  const h0 = await x.hash(RC); const t0 = Date.now(); await play().click(); note(`clicked (round ${round})`);
  let landed = -1; for (let i = 0; i < 100; i++) { await sleep(100); if ((await x.hash(RC)) !== h0) { landed = Date.now() - t0; break; } }
  note(`image changed after ${landed} ms; caption="${await x.caption()}"`);
  await sleep(1500);
  const t1 = Date.now(); await play().click(); note("clicked pause");
  const h1 = await x.hash(RC); await sleep(1500); const h2 = await x.hash(RC); note(`paused? frozen=${h1 === h2} (${Date.now() - t1} ms)`); await sleep(1500);
}
await browser.close();
