/** 🩻️ Fills the addNodalLoad command form argument by argument and reports after each step whether the execute button is still in the document. */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";

const app = APPS["3d"], verb = "addNodalLoad";
const browser = await chromium.launch();
const x = new Ctx(app, browser, { shots: fileURLToPath(new URL("../🗑️generated/regress-1207/", import.meta.url)) });
await x.init();
await x.boot();
const row = await x.commandRow(/Add Nodal Load/, verb);
const base = row.slice("command.".length), exec = () => x.page.locator(`[id="command-${base}-execute"]`);
const state = async tag => console.log(tag, "execute:", await exec().count(), "expanded:", await x.page.locator(`[id="${row}"]`).first().getAttribute("aria-expanded").catch(() => "?"), "args:", await x.page.locator(`[id^="${row}.arg."][id$=".input"]`).count());
await x.page.locator(`[id="${row}"]`).first().click(); await sleep(2000); await state("opened");
for (const k of ["nodeId", "dof", "caseId"]) {
  const loc = x.page.locator(`[id="${row}.arg.${k}.input"]`);
  const r = await x.chooseOption(loc, undefined, { other: "" }); await sleep(2000); await state(`after ${k} (${JSON.stringify(r).slice(0, 80)})`);
}
await x.page.locator(`[id="${row}.arg.value.input"]`).fill("1234").catch(e => console.log("fill", String(e).slice(0, 120))); await sleep(2000); await state("after value");
console.log("ERRORS:", JSON.stringify(x.consoleSince(0)));
await browser.close();
