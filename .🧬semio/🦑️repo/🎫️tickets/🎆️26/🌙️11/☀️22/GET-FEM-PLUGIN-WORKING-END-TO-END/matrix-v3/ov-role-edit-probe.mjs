/** 🔬 Does an Inspection edit land N ms after a role round trip? Usage: LAT_APP=3d EXP_PLAIN=1 WAIT=8000 node ov-role-edit-probe.mjs <outdir> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const a = APPS[process.env.LAT_APP ?? "3d"]; const plain = process.env.EXP_PLAIN === "1"; const wait = Number(process.env.WAIT ?? 8000);
const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(p => { if (p) localStorage.setItem("EXP_PLAIN", "1"); else localStorage.removeItem("EXP_PLAIN"); }, plain);
await x.boot(240000);
try {
  for (const to of ["Viewer", "Editor"]) { await x.btn(to).first().click(); await x.until(async () => (await x.isPressed(to)) === true, 30000, 20); await x.page.waitForTimeout(1500); }
  await x.page.waitForTimeout(wait); await x.solved(200000); await x.toSummary();
  const mark = x.mark(); const e = await x.editField(a.rows.node, "X", { keys: ["node.x"], value: 6.25, group: "Nodes", max: 15000 });
  console.log(`${plain ? "PLAIN" : "OVERLAP"} wait=${wait} edit: ${e.observed}`);
  for (const l of x.logs.slice(mark)) if (/sealed|refused/.test(l.text)) console.log(l.text.slice(0, 200));
} catch (err) { console.log("ERR", err.stack.slice(0, 400)); } finally { await browser.close(); }
