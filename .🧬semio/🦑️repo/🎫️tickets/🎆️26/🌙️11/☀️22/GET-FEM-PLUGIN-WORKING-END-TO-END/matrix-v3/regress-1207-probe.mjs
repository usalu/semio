/** 🩻️ Dumps the 3D combination inspection and the command panel ids that the add-term and action checks look for. Usage: node regress-1207-probe.mjs [3d] */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const app = APPS[process.argv[2] ?? "3d"];
const browser = await chromium.launch();
const x = new Ctx(app, browser, { shots: fileURLToPath(new URL("../🗑️generated/regress-1207/", import.meta.url)) });
await x.init();
await x.boot();
await x.selectRow(app.rows.combination, { group: "Combinations" });
console.log("INSPECTION:\n" + (await x.insp()));
console.log("INSPECTION ARIA:\n" + (await x.inspTree().ariaSnapshot().catch(e => String(e))).slice(0, 4000));
await x.panel("Command", true);
await x.sleep?.(1500);
console.log("COMMAND IDS:\n" + (await x.page.evaluate(() => [...document.querySelectorAll('[id^="command"]')].map(e => `${e.id} <${e.tagName.toLowerCase()} role=${e.getAttribute("role")}> ${(e.textContent ?? "").slice(0, 40)}`).slice(0, 120).join("\n"))));
console.log("ERRORS:", JSON.stringify(x.consoleSince(0)));
await browser.close();
