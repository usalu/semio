/** 🔬 2D analysis-setting re-solve timing: optional Mode list, then Deformation Scale, Modal Count, Buckling Count. Usage: node rs-count-probe.mjs <outdir> [Mode,Mode] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; const modes = process.argv[3] ? process.argv[3].split(",") : []; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["2d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const num = n => x.page.getByRole("spinbutton", { name: n, exact: true }).first();
const NL = String.fromCharCode(10);
const dump = async () => note("TEXT " + JSON.stringify((await x.text()).split(NL).filter(l => /Pending|Converged|Preparing|Mode [0-9]|Buckling mode|Residual|Updating|Failed|Diverged/.test(l)).slice(0, 8)));
const watch = async (label, ms) => { const t = Date.now(); let last = null; while (Date.now() - t < ms) { const c = await x.caption(); if (c !== last) { note(`${label} caption "${c}"`); last = c; } await sleep(1000); } };
for (const m of modes) { const r = await x.chooseOption(x.page.getByRole("combobox", { name: "Mode", exact: true }).first(), new RegExp("^" + m)); note("mode " + JSON.stringify(r)); await watch("mode " + m, 40000); }
for (const [n, v] of [["Deformation Scale", 500], ["Modal Count", 4], ["Buckling Count", 2]]) {
  await x.setField({ loc: num(n), role: "spinbutton", label: n }, v); note(`set ${n}=${v}`); await watch(n, 60000); await dump();
}
await x.page.screenshot({ path: `${out}/end.png` }); await browser.close();
