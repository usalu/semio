import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/fx-smoke/shots" }); await x.init();
try {
  await x.boot(200000); await x.utilsOpen();
  console.log(await x.page.evaluate(() => [...document.querySelectorAll("[role=radio],input[type=radio]")].map(e => e.outerHTML.slice(0, 220))));
} finally { await browser.close(); }
