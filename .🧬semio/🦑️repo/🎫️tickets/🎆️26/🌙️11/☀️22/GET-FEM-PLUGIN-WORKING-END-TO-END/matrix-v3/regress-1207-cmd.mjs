/** 🩻️ Opens the addNodalLoad command form of the 3D editor through the Command panel and dumps the ids the action checks wait for. */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";

const app = APPS[process.argv[2] ?? "3d"], verb = process.argv[3] ?? "addNodalLoad";
const browser = await chromium.launch();
const x = new Ctx(app, browser, { shots: fileURLToPath(new URL("../🗑️generated/regress-1207/", import.meta.url)) });
await x.init();
await x.boot();
const dump = async tag => console.log(`${tag}:\n` + (await x.page.evaluate(v => [...document.querySelectorAll("[id]")].map(e => e.id).filter(i => i.includes(v)).join("\n"), verb)));
const row = await x.commandRow(new RegExp(x.actionLabel(verb).source.replace(/\$$/, "")), verb);
console.log("ROW:", row);
await dump("BEFORE CLICK");
if (row) { await x.page.locator(`[id="${row}"]`).first().click({ timeout: 5000 }).catch(e => console.log("click", String(e).slice(0, 200))); await sleep(4000); }
await dump("AFTER CLICK");
console.log("ARIA:\n" + (await x.aria()).split("\n").filter(l => /Nodal|execute|Execute|Run/i.test(l)).slice(0, 40).join("\n"));
console.log("ERRORS:", JSON.stringify(x.consoleSince(0)));
await browser.close();
