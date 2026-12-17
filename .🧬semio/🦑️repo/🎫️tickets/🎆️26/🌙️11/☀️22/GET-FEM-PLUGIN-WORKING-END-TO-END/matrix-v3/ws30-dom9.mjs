import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const key = process.argv[2] ?? "3d", app = APPS[key], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const sleep = ms => new Promise(r => setTimeout(r, ms));
const attr = () => x.page.evaluate(() => document.querySelector(".semio-world-3d-host")?.getAttribute("data-hover-paint-id"));
const probe = async tag => { const out = []; for (const [px, py] of [[500, 655], [390, 450], [568, 464]]) { await x.page.mouse.move(px - 20, py - 20); await x.page.mouse.move(px, py, { steps: 4 }); await sleep(1500); out.push(await attr()); } console.log(tag, JSON.stringify(out)); };
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  await probe("fresh");
  const mode = process.argv[3];
  if (mode === "wheel") { await x.page.mouse.move(700, 800); await x.page.mouse.wheel(0, 5); }
  else if (mode === "downup") { await x.page.mouse.move(700, 800); await x.page.mouse.down(); await x.page.mouse.up(); }
  else if (mode === "keydown") { await x.page.keyboard.press("Shift"); }
  else if (mode === "resize") { await x.page.setViewportSize({ width: 1601, height: 1000 }); await x.page.setViewportSize({ width: 1600, height: 1000 }); }
  else if (mode === "panel") { await x.panel("Settings", true); await x.panel("Settings", false); }
  else if (mode === "moveinside") { await x.page.mouse.move(700, 800); for (let i = 0; i < 20; i++) await x.page.mouse.move(600 + i * 5, 700 + i * 3); }
  else if (mode === "again") { }
  else await x.page.mouse.click(700, 800);
  await sleep(2500); await probe("after " + mode);
} finally { await browser.close(); }
