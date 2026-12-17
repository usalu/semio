import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const sleep = ms => new Promise(r => setTimeout(r, ms));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  await x.panel("Settings", true); await sleep(2500);
  console.log(JSON.stringify(await x.page.evaluate(() => { const e = document.querySelector('[id$="fem2d-play-mesh.point-loads.control"],[id$="fem3d-play-mesh.point-loads.control"]'); const f = document.querySelector('[id$="play-mesh.point-loads"]'); return { ctl: e && e.outerHTML.slice(0, 500), field: f && f.outerHTML.slice(0,300) }; })));
  console.log(await x.page.getByRole("switch").count(), await x.page.getByRole("checkbox").count(), await x.page.getByRole("button", { name: /Refine at Point Loads/ }).count());
  const t = await x.text(); const i = t.indexOf("Mesh Quality"); console.log(t.slice(i, i + 500));
  const f = x.page.getByRole("spinbutton", { name: "Global Mesh Size", exact: true }).first();
  await f.fill("0"); await f.press("Enter"); await sleep(3000);
  const t2 = await x.text(); console.log("range msg:", /Outside the allowed range/.test(t2), "value:", await f.inputValue()); const k = t2.indexOf("Global Mesh Size"); console.log(t2.slice(k, k + 160));
  await x.panel("Results", true); await sleep(1500); const t3 = await x.text(); console.log(/Solver/.test(t3), [...t3.matchAll(/(Solver[^\n]*|Analysis[^\n]*)/g)].map(m => m[0]).slice(0, 10));
} finally { await browser.close(); }
