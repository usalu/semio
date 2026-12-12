import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/fx-smoke/shots" }); await x.init();
try {
  console.log("boot", await x.boot(200000));
  await x.openWorkbench().catch(() => {});
  for (let i = 0; i < 3; i++) {
    await x.panel("Settings", false);
    const r = await x.effect({ pressed: "Settings", appears: "\\bDriver\\b" }, () => x.btn("Settings").first().click({ timeout: 8000 }), { wait: 12000 });
    const txt = (await x.text()).slice(0, 300).replace(/\n+/g, " | ");
    console.log(i, JSON.stringify(r), txt);
    const r2 = await x.effect({ pressed: "Settings" }, async () => {}, { wait: 500 }).catch(e => String(e));
  }
} finally { await browser.close(); }
