import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "3d"] }; const out = new URL("../🗑️generated/checkout/probe", import.meta.url).pathname.slice(1); mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  await x.panel("Artifact", true);
  const hist = async tag => { const c = await x.commands(); console.log(tag, "nodes", await x.groupCount("Nodes"), "cmds", c.length, JSON.stringify(c.filter(s => !/Panel/.test(s)).slice(0, 8))); };
  await hist("start");
  console.log("commit", (await x.runAction("commitCheckpoint", {})).observed); await x.page.waitForTimeout(2000); await hist("after commit");
  console.log("add", (await x.runAction("addNode", { x: 7, y: 7, z: 0 }, { verify: { pre: async () => 0, post: async () => true } })).observed); await x.page.waitForTimeout(2000); await x.panel("Artifact", true); await hist("after add");
  console.log("dom", JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.checkoutCheckpoint"],[id*="framework.history.commitCheckpoint"]')].map(e => ({ id: e.id, tag: e.tagName, role: e.getAttribute("role"), dis: e.getAttribute("aria-disabled"), n: e.children.length })))));
  const row = x.page.locator('[id="panel:framework.panel.history/framework.history.checkoutCheckpoint"]').first();
  await x.panel("History", true); console.log("dom2", JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll('[id*="checkoutCheckpoint"]')].map(e => e.id + "|" + e.tagName + "|" + e.getAttribute("role"))))); console.log("row", await row.count(), await row.getAttribute("aria-disabled"), (await row.innerText()).slice(0, 60));
  const m = x.mark(); console.log("checkout", (await x.runAction("checkoutCheckpoint", {})).observed); await x.page.waitForTimeout(4000); await x.panel("Artifact", true); await hist("after checkout");
  console.log(x.logs.slice(m).filter(l => !/\[DEBUG\]|vite/.test(l.text)).map(l => l.type + " " + l.text.slice(0, 220)).slice(0, 15).join("\n"));
  console.log("alerts", JSON.stringify(await x.alerts()), "status", JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll("[role=status],[aria-live]")].map(e => (e.textContent ?? "").trim()).filter(Boolean).slice(0, 6))));
  console.log("logs", x.logs.slice(m).filter(l => /history|checkout|route|fault|refus/i.test(l.text)).slice(-14).map(l => l.type + " " + l.text.slice(0, 200)).join("\n"));
  await x.shot("probe");
} finally { await browser.close(); }
