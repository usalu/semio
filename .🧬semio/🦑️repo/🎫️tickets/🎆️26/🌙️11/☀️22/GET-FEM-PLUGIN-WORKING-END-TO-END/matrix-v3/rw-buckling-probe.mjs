/** 🔬 Buckling solve time: pick Buckling, sample caption every 5 s up to 420 s, then Modal, then Static. Usage: node rw-buckling-probe.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(1)}s ${s}`);
await x.panel("Results", true);
const mode = x.page.getByRole("combobox", { name: "Mode", exact: true }).first();
const mark = x.mark();
for (const [want, budget] of [[/Buckling/, 420], [/Modal/, 200], [/Static/, 200]]) {
  await x.chooseOption(mode, want); const t = Date.now(); let last = "";
  note(`picked ${want}`);
  while ((Date.now() - t) / 1000 < budget) { await sleep(3000); const c = await x.caption(); if (c !== last) { note(`  caption "${c}"`); last = c; } if (!/Preparing|Pending|queued|Solving/i.test(c) && c !== "" ) break; }
  note(`settled "${await x.caption()}" after ${((Date.now() - t) / 1000).toFixed(0)} s`);
}
for (const l of x.logs.slice(mark).filter(l => /error|fatal|refus|stale|panic/i.test(l.text)).slice(0, 10)) note(l.type + " " + l.text.slice(0, 300));
await browser.close();
