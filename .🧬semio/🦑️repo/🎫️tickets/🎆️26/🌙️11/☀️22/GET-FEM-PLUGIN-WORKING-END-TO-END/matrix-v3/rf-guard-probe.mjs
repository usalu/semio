import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; const value = Number(process.argv[3] ?? 0); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.solved(120000); note(`base "${await x.caption()}"`);
const mark = x.mark();
if (process.env.PRE) { const e0 = await x.editField(x.app.rows.material, "Young's Modulus", { keys: ["material.e"], value: 205000000000, group: "Materials" }); note("pre " + e0.observed); await x.solved(120000); note(`pre solved "${await x.caption()}"`); }
const e = await x.editField(x.app.rows.material, "Young's Modulus", { keys: ["material.e"], value, group: "Materials" });
note(`edit ${value}: ${e.observed}`);
for (let i = 0; i < 4; i++) { await sleep(5000); note(`cap "${await x.caption()}"`); }
await x.panel("Results", true);
const sc = x.page.getByRole("spinbutton", { name: "Deformation Scale", exact: true }).first();
await sc.click(); await x.page.keyboard.press("Control+a"); await x.page.keyboard.type("400"); await x.page.keyboard.press("Enter");
for (let i = 0; i < 4; i++) { await sleep(4000); note(`after scale edit cap "${await x.caption()}" doc=${(/Deformation Scale\s+(-?[\d.]+)/i.exec(await x.text()) ?? [])[1]}`); }
await x.page.keyboard.press("Control+z"); for (let i = 0; i < 3; i++) { await sleep(4000); note(`after undo cap "${await x.caption()}"`); }
await x.page.screenshot({ path: `${out}/shots/guard.png` });
for (const l of x.logs.slice(-60).filter(l => !/GL Driver/.test(l.text)).slice(-40)) note(l.type + " " + l.text.slice(0, 260));
await browser.close();
