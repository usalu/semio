import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
x.page.on("console", m => { if (/stock|refus/i.test(m.text())) console.log("[c]", m.text().slice(0, 260)); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {}); await x.toSummary?.();
  await x.page.mouse.move(700, 800); await sleep(1500); const h0 = await x.hash();
  for (const [px, py] of [[388, 502], [390, 420], [500, 655], [480, 640], [568, 464], [565, 540], [450, 665], [300, 400], [700, 800]]) {
    await x.page.mouse.move(px, py, { steps: 4 }); await sleep(1800); console.log(px, py, (await x.hash()) !== h0 ? "CHANGED" : "same");
    await x.page.mouse.move(700, 800); await sleep(1200);
  }
} finally { await browser.close(); }
