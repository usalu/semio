import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFileSync } from "node:fs";
const app = { ...APPS[process.env.LAT_APP ?? "2d"] }; const mode = process.argv[2] ?? "step";
const browser = await chromium.launch(); const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" }); await x.init();
await x.page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
const lines = []; x.page.on("console", m => lines.push([Date.now(), m.text()]));
console.log("boot", await x.boot(200000)); await x.toSummary(); await x.page.waitForTimeout(2000);
let act;
if (mode === "step") { await x.panel("Results", true); const b = x.page.locator('[id$="-play-results.transport.forward"]').first(); act = async () => b.click(); }
else { await x.panel("Artifact", true); await x.expandGroup("Nodes"); let i = 0; act = async () => { const row = await x.findRow(i++ % 2 ? app.rows.node2 : app.rows.node); await row.click(); }; }
await act(); await x.page.waitForTimeout(3000); await act(); await x.page.waitForTimeout(3000);
const t0 = Date.now(); lines.length = 0; await act(); await x.page.waitForTimeout(2500);
writeFileSync(`../🗑️generated/tp/diag-${process.env.LAT_APP ?? "2d"}-${mode}.txt`, lines.map(([t, s]) => `${t - t0} ${s.slice(0, 400)}`).join("\n"));
console.log(lines.length);
await browser.close();
