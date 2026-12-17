import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const sleep = ms => new Promise(r => setTimeout(r, ms));
const info = () => x.page.evaluate(() => ({ cbs: [...document.querySelectorAll('[role=combobox]')].map(e => (e.getAttribute("aria-label")||e.id||e.textContent).slice(0,60)), sw: [...document.querySelectorAll('[role=switch],[role=checkbox],input[type=checkbox]')].map(e => [e.tagName, e.getAttribute("role"), e.getAttribute("aria-label")||e.id].join("|")).slice(0,12) }));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  await x.panel("Settings", true); await sleep(2000);
  console.log("mesh", JSON.stringify(await info()));
  for (const n of ["General", "Theme"]) { await x.page.getByRole("tab", { name: n, exact: true }).click(); await sleep(1500); console.log(n, JSON.stringify(await info())); console.log((await x.page.locator("[id='framework.settings.language']").first().evaluate(e=>e.outerHTML.slice(0,600))));console.log(await x.page.getByRole("combobox").evaluateAll(l=>l.map(e=>e.id)));console.log(await x.page.getByRole("combobox",{name:/Language|Sprache/}).count(), await x.page.getByRole("combobox",{name:/Appearance/}).count()); }
} finally { await browser.close(); }
