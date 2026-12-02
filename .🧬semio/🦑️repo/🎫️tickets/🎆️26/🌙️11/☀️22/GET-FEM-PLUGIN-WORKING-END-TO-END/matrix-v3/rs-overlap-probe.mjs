/** 🔬 2D overlapping analysis edits: the second edit lands while the first re-solve is in flight. Usage: node rs-overlap-probe.mjs <outdir> [gapMs] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; const gap = Number(process.argv[3] ?? 6000); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["2d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
x.page.on("console", () => {});
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const num = n => x.page.getByRole("spinbutton", { name: n, exact: true }).first();
const watch = async (label, ms) => { const t = Date.now(); let last = null; while (Date.now() - t < ms) { const c = await x.caption(); if (c !== last) { note(`${label} caption "${c}"`); last = c; } await sleep(500); } };
for (const [n, v] of [["Modal Count", 4], ["Buckling Count", 2]]) { await x.setField({ loc: num(n), role: "spinbutton", label: n }, v); note(`set ${n}=${v}`); await watch(n, gap); }
await watch("tail", 40000); note("TEXT " + JSON.stringify((await x.text()).split(String.fromCharCode(10)).filter(l => l.trim()).slice(-60)));
for (const l of x.logs.slice(-400)) if (!/llat retire/.test(l.text)) note("LOG " + l.type + " " + l.text.slice(0, 260));
await x.page.screenshot({ path: `${out}/end.png` }); await browser.close();
