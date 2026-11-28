/** 🔬 Loop select probe 3: poll how long the panel readback lags a Loop pick, and what flips it. Usage: node rw-loop-probe3.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const txt = async name => (await x.page.getByRole("combobox", { name, exact: true }).first().textContent())?.trim();
await x.chooseOption(x.page.getByRole("combobox", { name: "Loop", exact: true }).first(), /^Once$/); note("picked Once");
let last = ""; for (let i = 0; i < 40; i++) { await sleep(1000); const t = await txt("Loop"); if (t !== last) { note(`loop readback "${t}"`); last = t; } if (i === 8) { await x.page.mouse.move(700, 500); note("mouse move"); } if (i === 14) { await x.page.getByRole("button", { name: /^Step \+$/ }).first().click(); note("clicked Step +"); } if (i === 20) { await x.panel("Results", false); await x.panel("Results", true); note("reopened panel"); } }
await browser.close();
