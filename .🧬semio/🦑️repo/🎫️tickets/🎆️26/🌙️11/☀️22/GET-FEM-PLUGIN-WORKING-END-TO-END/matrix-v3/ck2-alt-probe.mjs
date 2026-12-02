import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "2d"] }; const out = new URL("../🗑️generated/ckp2/alt-probe", import.meta.url).pathname.slice(1); mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  const sl = ms => x.page.waitForTimeout(ms);
  await x.panel("Artifact", true); await x.runAction("addNode", { x: 5, y: 5, z: 0 }, { verify: { pre: async () => 0, post: async () => true } }); await sl(2500);
  await x.runAction("commitCheckpoint", {}); await sl(2500);
  console.log("create", (await x.runAction("createAlternative", {})).observed); await sl(3000);
  await x.panel("History", true); await sl(1500);
  console.log(JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll("[id*='framework.history.alternative.']")].map(e => ({ tag: e.tagName, id: e.id, role: e.getAttribute("role"), ac: e.getAttribute("aria-current"), sel: e.getAttribute("aria-selected"), text: e.textContent, html: e.outerHTML.slice(0, 900) }))), null, 1));
} finally { await browser.close(); }
