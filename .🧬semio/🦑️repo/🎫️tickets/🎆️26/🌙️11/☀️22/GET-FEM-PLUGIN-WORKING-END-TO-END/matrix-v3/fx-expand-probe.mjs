import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/fx-smoke/shots" }); await x.init();
try {
  await x.boot(200000); await x.panel("Artifact", true);
  await x.findRow(/^Materials( \(\d+\))?$/);
  const dump = () => x.page.evaluate(() => [...document.querySelectorAll("[role=tree] [role=treeitem],[role=tree] [role=button]")].filter(e => /Material$/.test(e.textContent.trim())).map(e => [e.textContent.trim().slice(0, 40), e.offsetParent !== null, e.getBoundingClientRect().height, e.tagName, e.getAttribute("role")]));
  console.log("before", JSON.stringify(await dump()));
  const r = await x.effect({ newRow: { sel: "[role=tree] [role=treeitem],[role=tree] [role=button]", re: " Material$" } }, async () => { await x.expandGroup("Materials"); }, { wait: 3000 });
  console.log(JSON.stringify(r), "after", JSON.stringify(await dump()));
} finally { await browser.close(); }
