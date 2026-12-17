import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const sleep = ms => new Promise(r => setTimeout(r, ms));
let on = false; const seen = new Map();
x.page.on("console", m => { if (on) { const k = m.text().slice(0, 200); seen.set(k, (seen.get(k) ?? 0) + 1); } });
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  const attr = () => x.page.evaluate(() => document.querySelector(".semio-world-3d-host")?.getAttribute("data-hover-paint-id"));
  await x.page.mouse.move(700, 800); await sleep(2000); on = true; console.log("rest", await attr());
  await x.page.mouse.click(700, 800); await sleep(2500); console.log("after click", await attr(), JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll("[data-hover-paint-id],[data-selected-id]")].map(e => e.className.slice(0, 30)))));
  await x.page.mouse.move(700, 800); await sleep(1500);
  for (const [px, py] of [[390, 450], [388, 502], [500, 655], [480, 640], [568, 464], [450, 665], [1000, 600], [1190, 500]]) { await x.page.mouse.move(px - 20, py - 20); await x.page.mouse.move(px, py, { steps: 5 }); await sleep(1500); console.log(px, py, await attr()); }
  console.log([...seen].map(([k, n]) => n + "x " + k).join("\n").slice(0, 800));
} finally { await browser.close(); }
