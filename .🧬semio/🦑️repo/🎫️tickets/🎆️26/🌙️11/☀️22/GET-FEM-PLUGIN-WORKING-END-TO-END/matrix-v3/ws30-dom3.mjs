import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const sleep = ms => new Promise(r => setTimeout(r, ms));
const st = async t => console.log(t, JSON.stringify(await x.page.evaluate(() => ({ tabs: [...document.querySelectorAll('[role=tab]')].map(e => e.textContent.trim() + (e.offsetParent ? "" : "(hidden)")), mesh: document.querySelectorAll('[id*="play-mesh"]').length, cb: [...document.querySelectorAll('[role=combobox]')].length }))), await x.isPressed("Settings"));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  await st("a"); await x.panel("Settings", true); await st("b"); await sleep(1500); await st("c");
  const t = x.page.getByRole("tab", { name: /^(Mesh|Netz)$/ }).first(); console.log("vis", await x.visible(t));
  await x.panel("Settings", false); await st("closed");
  await x.setLanguage("Deutsch"); await st("de"); await x.setLanguage("English"); await st("en");
  const cb = x.page.getByRole("combobox", { name: /^(Appearance|Erscheinungsbild)$/ }).first(); console.log("cb", await cb.count());
  await x.settingsTab(() => cb, /^(General|Allgemein)$/); await st("gen"); console.log("cb", await cb.count());
} finally { await browser.close(); }
