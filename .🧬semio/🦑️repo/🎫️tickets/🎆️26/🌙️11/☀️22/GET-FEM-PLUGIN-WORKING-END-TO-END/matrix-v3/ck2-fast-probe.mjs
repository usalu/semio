import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "2d"] }; const out = new URL("../🗑️generated/ckp2/fast-probe", import.meta.url).pathname.slice(1); mkdirSync(out + "/shots", { recursive: true });
const settle = Number(process.argv[3] ?? 0);
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  const sl = ms => x.page.waitForTimeout(ms);
  const hist = async tag => { await x.panel("History", true); await sl(500); console.log(tag, JSON.stringify(await x.page.evaluate(() => (document.querySelector("[id*='framework.panel.history']")?.closest("[role=tree],[role=region],div")?.innerText ?? "").replace(/\n+/g, "|").slice(0, 900)))); };
  await x.panel("Artifact", true);
  await x.runAction("addNode", { x: 5, y: 5, z: 0 }, { verify: { pre: async () => 0, post: async () => true } }); await sl(2500); await x.panel("Artifact", true);
  console.log("commit", (await x.runAction("commitCheckpoint", {})).observed); await sl(2500); await x.panel("Artifact", true);
  const n0 = await x.groupCount("Nodes"); console.log("n0", n0);
  const m = x.mark();
  x.page.on("console", () => {}); const e = await x.runAction("addNode", { x: 7, y: 7, z: 0 }, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === n0 + 1 }, timeout: 60000 });
  console.log("edit", e.observed, "nodes", await x.groupCount("Nodes"));
  if (settle) await sl(settle);
  await hist("before checkout");
  const t0 = Date.now();
  console.log("checkout", (await x.runAction("checkoutCheckpoint", {})).observed);
  await x.panel("Artifact", true);
  for (const w of [500, 1500, 4000, 10000, 20000]) { await sl(w); console.log("t+", Date.now() - t0, "nodes", await x.groupCount("Nodes")); }
  await hist("after checkout");
  console.log("LOGS\n" + x.logs.slice(m).filter(l => !/\[vite\]|llat retire|typed-operation slots/.test(l.text)).map(l => l.type + " " + l.text.slice(0, 300)).slice(0, 80).join("\n"));
  await x.shot("fast");
} finally { await browser.close(); }
