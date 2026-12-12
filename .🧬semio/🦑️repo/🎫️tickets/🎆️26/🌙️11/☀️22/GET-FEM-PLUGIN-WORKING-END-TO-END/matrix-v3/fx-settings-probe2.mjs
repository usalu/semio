import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/fx-smoke/shots" }); await x.init();
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  for (const name of ["Results", "Settings"]) {
    await x.panel(name, false); const sel = await x.tag(x.btn(name).first());
    for (const spec of [{ pressed: { sel } }, { metric: { name: "count", arg: '[id*="-play-results"]', op: "gt", n: "base" } }, { appears: "\\bDriver\\b" }]) {
      await x.panel(name, false);
      const r = await x.effect(spec, () => x.btn(name).first().click({ timeout: 8000 }), { wait: 3000 });
      console.log(name, JSON.stringify(spec), r.fired, r.ms, "tagged still:", await x.page.evaluate(() => document.querySelectorAll("[data-fx-target]").length));
    }
  }
} finally { await browser.close(); }
