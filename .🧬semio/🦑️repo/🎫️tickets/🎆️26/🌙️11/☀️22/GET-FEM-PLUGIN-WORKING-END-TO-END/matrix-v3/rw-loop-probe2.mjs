/** 🔬 Loop select probe 2: does Source still switch afterwards, are there console lines. Usage: node rw-loop-probe2.mjs <outdir> */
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
const pick = async (name, re) => { const r = await x.chooseOption(x.page.getByRole("combobox", { name, exact: true }).first(), re); await sleep(2500); note(`${name} -> ${r.picked}: now "${await txt(name)}" caption "${await x.caption()}"`); };
const mark = x.mark();
await pick("Loop", /^Once$/); await pick("Source", /Live/); await pick("Loop", /^Ping-Pong$/); await pick("Waveform", /^Sine$/); await pick("Mode", /Modal/);
note("logs total " + x.logs.length + " since " + x.logs.slice(mark).length);
for (const l of x.logs.slice(mark).slice(-25)) note(l.type + " " + l.text.slice(0, 250));
await browser.close();
