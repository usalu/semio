/** 🔬 Polls one inspection edit once a second after Enter: the field value, its focus, the results caption and the shell's command lane text, to see which surface the readback waits for. Usage: node edit-poll.mjs <2d|3d> <row> <group> <label> <value> --out dir */
import { mkdirSync, writeFileSync } from "node:fs";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const [appKey, row, group, label, value] = process.argv.slice(2);
const out = process.argv[process.argv.indexOf("--out") + 1];
mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[appKey], browser, { out, shots: `${out}/shots` });
await x.init();
const shell = [];
x.page.on("console", m => { const t = m.text(); if (/os-shell|command|stalled|refused/.test(t) && !/\[TRACE\]/.test(t)) shell.push([Date.now(), t.slice(0, 300)]); });
await x.boot(420000);
await x.selectRow(new RegExp(row), { group });
const f = await x.field(label);
await f.loc.fill(String(value));
const t0 = Date.now();
await f.loc.press("Enter");
const rows = [];
for (let s = 0; s <= 30; s++) {
  const g = (await x.field(label)) ?? f;
  const v = await x.readField(g).catch(e => `ERR ${e.message.slice(0, 60)}`);
  const focused = await g.loc.evaluate(e => e === document.activeElement).catch(() => null);
  rows.push({ s: Math.round((Date.now() - t0) / 100) / 10, value: v, focused, caption: (await x.caption().catch(() => "?")).slice(0, 80) });
  if (s === 3 || s === 12) await x.shot(`poll-${s}`);
  await new Promise(r => setTimeout(r, 1000));
}
writeFileSync(`${out}/poll.json`, JSON.stringify({ rows, shell: shell.filter(([t]) => t >= t0 - 1000).map(([t, s]) => [t - t0, s]) }, null, 1));
for (const r of rows) console.log(JSON.stringify(r));
await browser.close();
