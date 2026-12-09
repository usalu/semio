/** ⏱️ Times one inspection edit end to end: boots the app with guest diagnostics, edits one field and writes every console line with its offset from the commit plus a per-500 ms histogram of normalized line kinds. Usage: node edit-timeline.mjs <2d|3d> <row> <group> <label> [value] --out dir */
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
await x.page.addInitScript(() => { try { globalThis.localStorage?.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
const lines = [];
x.page.on("console", m => lines.push([Date.now(), m.text()]));
await x.boot(420000);
const s = await x.selectRow(new RegExp(row), { group });
const t0 = Date.now();
const r = s.ok ? await x.editField(new RegExp(row), label, { value, group, stay: true }) : { observed: s.why };
const t1 = Date.now();
const norm = t => t.replace(/\d+/g, "N").slice(0, 110);
const hist = new Map();
for (const [t, text] of lines.filter(([t]) => t >= t0 - 2000)) { const b = Math.floor((t - t0) / 500) * 500; const k = `${String(b).padStart(6)} ${norm(text)}`; hist.set(k, (hist.get(k) ?? 0) + 1); }
writeFileSync(`${out}/timeline.txt`, lines.filter(([t]) => t >= t0 - 2000).map(([t, text]) => `${t - t0} ${text.slice(0, text.includes("wait=Some") ? 6000 : 600)}`).join("\n"));
writeFileSync(`${out}/histogram.txt`, [...hist].map(([k, n]) => `${k} x${n}`).join("\n"));
console.log(JSON.stringify({ observed: r.observed, editMs: t1 - t0, lines: lines.length }));
await browser.close();
