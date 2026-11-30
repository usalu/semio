import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "2d"] }; const out = new URL("../🗑️generated/checkout/a11y", import.meta.url).pathname.slice(1);
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  await x.panel("History", true); await x.page.waitForTimeout(1500);
  console.log(JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll("[id^='panel:framework.panel.history/framework.history.']")].map(e => ({ id: e.id.split("history/")[1], tag: e.tagName, role: e.getAttribute("role"), ad: e.getAttribute("aria-disabled"), d: e.disabled ?? null, label: e.getAttribute("aria-label") })))));
} finally { await browser.close(); }
