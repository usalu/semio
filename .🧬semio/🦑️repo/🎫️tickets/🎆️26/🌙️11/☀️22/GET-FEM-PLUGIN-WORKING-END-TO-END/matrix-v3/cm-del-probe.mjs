/** 🔬 2D keyboard delete probe: pick a node on the canvas, press Delete/Backspace, log counts, focus, notices and console. Usage: node cm-del-probe.mjs <2d|3d> <outdir> [canvas|tree] [Delete|Backspace] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [key, out, via = "canvas", keyName = "Delete"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key]; const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
const c0 = await x.counts(); console.log("counts0", JSON.stringify(c0));
let r;
if (via === "canvas") { r = await x.pickAt(a.nodeA); await x.page.mouse.move(...a.nodeA.at); }
else { r = await x.selectRow(a.rows.element2, { group: "Elements" }); await x.page.evaluate(() => document.activeElement?.blur?.()); await x.hover(...a.wheel, 400); }
console.log("pick", JSON.stringify(r));
const focus = async () => x.page.evaluate(() => ({ tag: document.activeElement?.tagName, id: document.activeElement?.id, cls: String(document.activeElement?.className).slice(0, 80), hasFocus: document.hasFocus() }));
console.log("focus before", JSON.stringify(await focus()));
const mark = x.mark();
await x.page.keyboard.press(keyName); await sleep(4000);
console.log("counts1", JSON.stringify(await x.counts()));
console.log("focus after", JSON.stringify(await focus()));
console.log("notices", JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll('[role="status"],[role="alert"],[aria-live]')].map(e => e.innerText).filter(Boolean).slice(0, 6))));
for (const l of x.logs.slice(mark).filter(l => !/GL Driver|DEBUG/.test(l.text))) console.log(l.type, l.text.slice(0, 400));
await x.shot("cm-del-after");
await browser.close();
