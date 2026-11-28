/** 🔬 Loop/Waveform select probe: pick an option, dump control html, console and caption over time. Usage: node rw-loop-probe.mjs <outdir> */
import { chromium } from "playwright";
import { writeFileSync, mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const sel = '[id$="-play-results.loop.control"]';
note("count " + await x.page.locator(sel).count());
const dump = async () => note(await x.page.locator(sel).first().evaluate(e => e.outerHTML.slice(0, 600) + " | text=" + e.textContent + " | value=" + (e.value ?? "")));
await dump();
const mark = x.mark();
const c = x.page.getByRole("combobox", { name: "Loop", exact: true }).first(); note("combobox count " + await c.count());
const r = await x.chooseOption(c, /^Ping-Pong$/); note(JSON.stringify(r));
for (let i = 0; i < 6; i++) { await sleep(1500); await dump(); note("caption " + await x.caption()); }
note(JSON.stringify(x.logs.slice(mark).map(l => l.type + " " + l.text.slice(0, 200))));
await browser.close();
