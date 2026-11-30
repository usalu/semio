/** 🔬 Focus-entity probe: boot, select a node, zoom, press Inspection Focus, log hashes and console. Usage: node sf-focus-probe.mjs <2d|3d> <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [key, out] = [process.argv[2], process.argv[3]]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key]; const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(180000);
await x.panel("Inspection", true);
const r = await x.selectRow(a.rows.node, { group: "Nodes" }); console.log("select", r.ok, JSON.stringify(r.sel));
const mark = x.mark();
const h00 = await x.hash(); await x.page.mouse.move(...a.wheel); await x.page.mouse.wheel(0, 700); await sleep(2500); const h0 = await x.hash(); console.log("wheel changed", h00 !== h0);
await x.shot("sf-before");
if (process.argv[4]) { await x.page.mouse.click(...(process.argv[4]==="model" ? [560, 45] : [850, 45])); await sleep(800); await x.panel("Inspection", true); await sleep(500); }
console.log("buttons", await x.inspTree().getByRole("button").allInnerTexts());
await x.inspTree().getByRole("button", { name: "Focus", exact: true }).first().click({ timeout: 6000 });
console.log("changed ms", await x.changed(h0, null, 8000));
await x.shot("sf-after");
for (const l of x.logs.slice(mark).filter(l => !/DEBUG/.test(l.text))) console.log(l.type, l.text.slice(0, 400));
await browser.close();
