import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "2d"] }; const out = new URL("../🗑️generated/checkout/probe3", import.meta.url).pathname.slice(1); mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  const hp = async tag => { await x.panel("History", true); await x.page.waitForTimeout(800); console.log(tag, "HIST", JSON.stringify(await x.page.evaluate(() => (document.querySelector("[id*='framework.panel.history']")?.closest("[role=tree],[role=region],div")?.innerText ?? "").slice(0, 900)))); };
  await x.panel("Artifact", true);
  console.log("n0", await x.groupCount("Nodes"));
  await hp("start");
  console.log("pre-add", (await x.runAction("addNode", { x: 5, y: 5, z: 0 }, { verify: { pre: async () => 0, post: async () => true } })).observed); await x.page.waitForTimeout(2000); await x.panel("Artifact", true); console.log("n pre", await x.groupCount("Nodes"));
  console.log("commit", (await x.runAction("commitCheckpoint", {})).observed); await x.page.waitForTimeout(2000); await hp("after commit");
  await x.panel("Artifact", true);
  console.log("add", (await x.runAction("addNode", { x: 7, y: 7, z: 0 }, { verify: { pre: async () => 0, post: async () => true } })).observed); await x.page.waitForTimeout(2000);
  await hp("after add"); await x.panel("Artifact", true); console.log("n1", await x.groupCount("Nodes"));
  const m = x.mark();
  console.log("checkout", (await x.runAction("checkoutCheckpoint", {})).observed);
  for (const w of [1000, 4000, 10000]) { await x.page.waitForTimeout(w); await x.panel("Artifact", true); console.log("nodes after", w, await x.groupCount("Nodes")); }
  await hp("after checkout");
  console.log("logs", x.logs.slice(m).filter(l => !/vite/.test(l.text)).map(l => l.type + " " + l.text.slice(0, 260)).slice(0, 40).join("\n"));
  await x.shot("probe2");
} finally { await browser.close(); }
