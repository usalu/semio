import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  console.log(JSON.stringify(await x.page.evaluate(() => { const c = document.querySelector(".semio-world-3d-host canvas"); const names = []; for (let e = c; e && names.length < 40; e = e.parentElement) names.push(e.tagName + ":" + Object.getOwnPropertyNames(e).filter(n => /r3f|react|three|store/i.test(n)).join("|")); return names; })));
} finally { await browser.close(); }
