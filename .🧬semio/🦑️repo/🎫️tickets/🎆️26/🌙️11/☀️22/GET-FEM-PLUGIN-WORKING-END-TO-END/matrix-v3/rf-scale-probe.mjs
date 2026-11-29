import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.solved(120000); note(`base "${await x.caption()}"`);
await x.panel("Results", true);
const sc = x.page.getByRole("spinbutton", { name: "Deformation Scale", exact: true }).first();
await sc.click(); await x.page.keyboard.press("Control+a"); await x.page.keyboard.type("400"); await x.page.keyboard.press("Enter");
for (let i = 0; i < 6; i++) { await sleep(4000); note(`after scale edit cap "${await x.caption()}"`); }
await x.page.keyboard.press("Control+z"); for (let i = 0; i < 3; i++) { await sleep(4000); note(`after undo cap "${await x.caption()}"`); }
await browser.close();
