/** 🧷️ Lists the Command panel's clipboard rows before and after Copy, to see whether Paste is ever offered. Usage: node clip-rows-probe.mjs <2d|3d> <out> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const a = APPS[process.argv[2]]; const out = process.argv[3]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(300000); await x.solved(300000);
const rows = async () => { await x.panel("Command", true); await x.page.waitForTimeout(1500); return x.page.evaluate(() => [...document.querySelectorAll('[id^="command."]')].map(e => `${e.id} [${e.getAttribute("role")}] ${(e.textContent ?? "").trim().slice(0, 40)}`).filter(s => /cop|cut|past|clip|edit/i.test(s))); };
console.log("BEFORE", JSON.stringify(await rows(), null, 1));
await x.panel("Command", false).catch(() => {});
await x.selectRow(a.rows.element, { group: "Elements" });
const c = await x.runAction("copy", {}); console.log("copy", c.pass, c.observed);
console.log("AFTER", JSON.stringify(await rows(), null, 1));
console.log("FORM", JSON.stringify(await x.page.evaluate(() => { const f = document.querySelector('[id="command.category.edit.form"]'); const root = f?.closest("[id^=\"command.category.edit\"]")?.parentElement ?? document; return [...root.querySelectorAll("[id]")].map(e => e.id).filter(i => /paste|edit|execute|reset/i.test(i)); }), null, 1));
console.log("EXEC", JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll("[id*=execute],[id*=Execute]")].map(e => e.id))));
await x.shot("rows"); await browser.close();
