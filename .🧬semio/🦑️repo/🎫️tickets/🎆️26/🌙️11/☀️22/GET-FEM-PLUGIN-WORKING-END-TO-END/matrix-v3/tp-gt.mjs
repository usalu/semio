import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { activateGuestTrace, writeGuestTrace } from "./guest-trace.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/tp/", import.meta.url));
const a = APPS[process.argv[2] ?? "2d"]; const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: out }); await x.init();
await activateGuestTrace(x.page);
console.log("boot", await x.boot(150000)); await x.toSummary(); await x.page.waitForTimeout(1500);
const mode = process.argv[3] ?? "tree";
let act;
if (mode === "tree") { await x.panel("Artifact", true); await x.expandGroup("Nodes"); act = async i => { const row = await x.findRow(i % 2 ? a.rows.node2 : a.rows.node); await row.scrollIntoViewIfNeeded(); await x.page.waitForTimeout(1000); await row.click(); }; }
else { await x.panel("Results", true); act = async () => { await x.page.locator('[id$="-play-results.transport.forward"]').first().click(); }; }
await act(0); await x.page.waitForTimeout(3000); await act(1); await x.page.waitForTimeout(3000);
await writeGuestTrace(x.page, out + "gt0.json");
await act(2); await x.page.waitForTimeout(3000);
await writeGuestTrace(x.page, out + `gt-${process.argv[2] ?? "2d"}-${mode}.json`);
await browser.close();
