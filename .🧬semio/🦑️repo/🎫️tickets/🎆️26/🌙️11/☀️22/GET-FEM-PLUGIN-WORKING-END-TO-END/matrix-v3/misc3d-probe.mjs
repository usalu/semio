/** 🔬 3D invalid Young's Modulus then reselect probe. Usage: node misc3d-probe.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS["3d"]; const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(420000);
const note = s => console.log(s);
const m0 = x.mark();
const e = await x.editField(a.rows.material, "Young's Modulus", { keys: ["material.e"], value: Number(process.argv[3] ?? 0), group: "Materials" }); note(JSON.stringify(e));
await sleep(8000);
note("INSPECTION " + (await x.insp()).slice(0, 300));
const s = await x.selectRow(a.rows.material, { group: "Materials" }); note("reselect " + JSON.stringify(s).slice(0, 300));
await x.page.screenshot({ path: `${out}/end.png` });
writeFileSync(`${out}/console.txt`, x.logs.slice(m0).map(l => `${l.type} ${l.text}`).join("\n"));
await browser.close();
