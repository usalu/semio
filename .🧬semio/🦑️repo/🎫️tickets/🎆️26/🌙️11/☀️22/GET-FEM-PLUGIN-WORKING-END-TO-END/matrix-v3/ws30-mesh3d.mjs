import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
x.page.on("console", m => { const t = m.text(); if (/fault|refus|error|Credits|sectionNested|panic/i.test(t) && !/g3d-probe|GL Driver/.test(t)) console.log("[c]", m.type(), t.slice(0, 400)); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
try {
  await x.boot(300000); await x.openWorkbench().catch(() => {});
  await x.panel("Settings", true); await sleep(3000);
  console.log(JSON.stringify(await x.page.evaluate(() => ({ tabs: [...document.querySelectorAll("[role=tab]")].map(e => e.textContent.trim()), ids: [...document.querySelectorAll('[id*="play-mesh"]')].map(e => e.id.replace(/^panel:/, "")).filter(i => !/\.(label|description|title)$/.test(i)).slice(0, 60), text: document.body.innerText.slice(document.body.innerText.indexOf("Mesh Settings"), document.body.innerText.indexOf("Mesh Settings") + 200) }))));
  await x.page.screenshot({ path: "../🗑️generated/ws30/mesh3d.png" });
} finally { await browser.close(); }
