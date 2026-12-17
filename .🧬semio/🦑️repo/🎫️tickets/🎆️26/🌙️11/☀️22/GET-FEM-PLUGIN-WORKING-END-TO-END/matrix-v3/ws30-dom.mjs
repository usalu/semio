import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const dump = async tag => console.log(tag, JSON.stringify(await x.page.evaluate(() => ({
  tabs: [...document.querySelectorAll('[role=tab]')].map(e => [e.textContent.trim().slice(0,30), e.id, e.getAttribute("aria-selected")]),
  btns: [...document.querySelectorAll('button')].map(e => (e.getAttribute("aria-label")||e.textContent).trim().slice(0,30)).slice(0,60),
  ids: [...document.querySelectorAll('[id*="play-mesh"],[id*="panel"]')].map(e=>e.id).slice(0,30),
  text: document.body.innerText.slice(0,900) }))));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  await x.panel("Settings", true); await new Promise(r=>setTimeout(r,2500)); console.log(JSON.stringify(await x.page.evaluate(() => ({mesh:[...document.querySelectorAll('[id*="play-mesh"]')].map(e=>e.id).slice(0,12), tabsel:[...document.querySelectorAll('[role=tab]')].map(e=>[e.textContent.trim(),e.getBoundingClientRect().width]), roles:[...document.querySelectorAll('[role=switch],[role=checkbox]')].map(e=>[e.getAttribute("role"),e.getAttribute("aria-label")||e.id]).slice(0,10), text:document.body.innerText.slice(0,1800)}))));
} finally { await browser.close(); }
