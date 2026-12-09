/** 🩻️ addNode then addBar through the Command panel: dumps every arg field, validation state and notices. */
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";

const out = fileURLToPath(new URL("../🗑️generated/addbar/probe/", import.meta.url));
const browser = await chromium.launch();
const x = new Ctx(APPS["2d"], browser, { out, shots: out + "shots" });
await x.init(); await x.boot(240000);
const dump = async tag => console.log(tag + ":\n" + JSON.stringify(await x.page.evaluate(() => {
  const root = document.querySelector('[id^="command-"][id$=".addBar-execute"]')?.closest("[id^='command.']") ?? document.body;
  const ex = document.querySelector('[id^="command-"][id$=".addBar-execute"]');
  return { exec: ex && { id: ex.id, ariaDisabled: ex.getAttribute("aria-disabled"), disabled: ex.disabled, title: ex.title, describedby: ex.getAttribute("aria-describedby") },
    fields: [...document.querySelectorAll('[id*=".addBar.arg."]')].map(e => ({ id: e.id, tag: e.tagName, role: e.getAttribute("role"), value: e.value ?? e.textContent?.trim(), invalid: e.getAttribute("aria-invalid"), disabled: e.getAttribute("aria-disabled") ?? e.disabled, desc: e.getAttribute("aria-describedby"), err: e.getAttribute("aria-errormessage") })),
    reason: [...document.querySelectorAll('[id$="-reason"]')].map(e => e.id + "=" + e.textContent.trim()),
    notices: [...document.querySelectorAll('[id*="addBar"]')].filter(e => !/\.arg\./.test(e.id)).map(e => e.id + "|" + e.textContent.trim().slice(0, 100)),
    alerts: [...document.querySelectorAll("[role=alert],[role=status]")].map(e => e.textContent.trim()).filter(Boolean) };
}), null, 1));
const add = await x.runAction("addNode", { x: 2, y: 2, z: 0 }, { verify: await (async () => { const c = async () => x.groupCount("Nodes"); const pre = await c(); return { pre: async () => pre, post: async p => (await c()) > p }; })() });
console.log("addNode", JSON.stringify(add));
const nodes = await x.entityIds("Nodes"); console.log("nodes", nodes);
const a0 = await x.refId("Nodes", 0), a1 = await x.refId("Nodes", 1);
console.log("refIds", a0, a1);
const vals = { start: a0, end: a1, materialId: await x.refId("Materials"), sectionId: await x.refId("Sections") }; console.log("vals", JSON.stringify(vals), "secIds", JSON.stringify(await x.entityIds("Sections")), "matIds", JSON.stringify(await x.entityIds("Materials")));
const surf = await x.verbSurface("addBar", "model", {}); x.surf = surf; console.log("surf", surf.kind, surf.rowId);
if (!(await x.execLoc("addBar").count())) await surf.item.click({ timeout: 8000 });
await sleep(1500);
await dump("OPENED");
const found = await x.argIds("addBar"); console.log("args", JSON.stringify(found));
await x.page.screenshot({ path: out + "shots/opened.png" });
for (const [k, v] of Object.entries(vals)) { await x.argLoc("addBar", k).fill(String(v)); await dump("FILLED " + k); }
for (let i = 0; i < 1; i++) { await sleep(3000); await dump("T+" + (i + 1) * 3); }
await browser.close();
