import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const RC = x.app.resultsClip; const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const ph = () => x.page.getByRole("slider", { name: "Phase", exact: true }).first();
const st = async () => `phase=${await ph().evaluate(e => e.tagName + ":" + (e.value ?? e.getAttribute("aria-valuenow")))} hash=${await x.hash(RC)} cap="${await x.caption()}"`;
note("base " + await st());
await x.solved(120000); note("solved " + await st());
const mark = x.mark();
for (const k of ["Home", "End", "ArrowLeft", "ArrowLeft"]) { await ph().focus(); await ph().press(k); for (const d of [1500, 3000, 4000]) { await sleep(d); note(`${k} +${d} ${await st()}`); } }
await x.page.screenshot({ path: `${out}/shots/phase.png` });
for (const l of x.logs.slice(mark).slice(-10)) note(l.type + " " + l.text.slice(0, 200));
await browser.close();
