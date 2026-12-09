/** 🩻️ Drives the opened addNodalLoad command form step by step (fill Node, open Degree of Freedom, Escape) and reports after each step how many argument inputs and options the document holds. */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";

const app = APPS["3d"];
const browser = await chromium.launch();
const x = new Ctx(app, browser, { shots: fileURLToPath(new URL("../🗑️generated/regress-1207/", import.meta.url)) });
await x.init();
await x.boot(300000);
console.log("booted");
const row = await x.commandRow(/Add Nodal Load/, "addNodalLoad");
const args = () => x.page.locator(`[id^="${row}.arg."][id$=".input"]`).count();
const arg = k => x.page.locator(`[id="${row}.arg.${k}.input"]`);
const kind = loc => loc.evaluate(e => `${e.tagName} role=${e.getAttribute("role")}`).catch(() => "gone");
await x.page.locator(`[id="${row}"]`).first().click(); await sleep(2000);
console.log("opened args", await args(), "node", await kind(arg("nodeId")), "dof", await kind(arg("dof")), "case", await kind(arg("caseId")));
await arg("nodeId").fill("n20_l1"); await sleep(1500);
console.log("after fill args", await args());
await arg("dof").click(); await sleep(1500);
console.log("after dof click args", await args(), "options", await x.page.locator('[role="option"]').count(), "focused", await x.page.evaluate(() => document.activeElement?.id ?? document.activeElement?.tagName));
console.log("options:", (await x.page.locator('[role="option"]').allTextContents()).join("|"));
await x.page.getByRole("option", { name: /Tx/ }).first().click(); await sleep(2000);
console.log("after pick args", await args(), "exec", await x.page.locator(`[id="command-${row.slice(8)}-execute"]`).count(), "command open", await x.isPressed("Command"));
await arg("value").fill("1234").catch(e => console.log("value", String(e).slice(0, 100))); await sleep(1500);
console.log("after value args", await args(), "exec", await x.page.locator(`[id="command-${row.slice(8)}-execute"]`).count(), "disabled", await x.page.locator(`[id="command-${row.slice(8)}-execute"]`).getAttribute("aria-disabled").catch(() => "gone"));
console.log("ERRORS:", JSON.stringify(x.consoleSince(0)));
await browser.close();
