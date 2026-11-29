import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.APP ?? "3d"] }; const a = app; const out = "C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/misc1129/dc"; mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
const steps = (process.env.S ?? "support,loadNodal,solid,combination").split(",");
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  await x.toSummary();
  const G = { support: "Supports", loadNodal: "Load Cases", solid: "Solids", combination: "Combinations", loadCase: "Load Cases", region: "Regions", loadArea: "Load Cases", node2: "Nodes" };
  for (const k of steps) {
    const smk = x.mark(); const r = await x.selectRow(k === "support" ? a.rows.supportB ?? a.rows.support : a.rows[k], { group: G[k] });
    const insp = (await x.insp()).slice(0, 140);
    console.log(k, "select", r.ok, insp, "SELLOGS", JSON.stringify(x.logs.slice(smk).map(l => l.type + ":" + l.text.slice(0, 200)).filter(t => !/vite/.test(t)))); if (!r.ok) { console.log("TREE", JSON.stringify((await x.artTree().innerText()).split(String.fromCharCode(10)).join(" | ").slice(0, 900))); await x.shot("noregion"); }
    if (k === steps[steps.length - 1]) { await x.shot("before-delete"); }
    const mk = x.mark(); const del = x.btn("Delete"); console.log("delete buttons", await del.count());
    await del.last().click({ timeout: 6000 }).catch(async e => { console.log("CLICKFAIL", String(e).slice(0, 80)); await x.shot("clickfail"); }); await x.page.waitForTimeout(Number(process.env.W ?? 3500)); console.log("LOGS", JSON.stringify(x.logs.slice(mk).filter(l => !/\[vite\]|Download the React/.test(l.text)).map(l => l.type + ":" + l.text.slice(0, 300)))); console.log("alerts", JSON.stringify(await x.page.getByRole("alert").allInnerTexts()), "console", JSON.stringify(x.consoleSince(0)).slice(0,600));
    console.log(k, "after", JSON.stringify(await x.counts()), (await x.insp()).slice(0, 100));
  }
  if (process.env.ADD) { const mk = x.mark(); const g0 = await x.counts(); const r = await x.runAction("addNode", { x: 1.5, y: 1.5, z: 0 }); await x.page.waitForTimeout(3000); console.log("ADD", JSON.stringify(r).slice(0, 200), JSON.stringify(g0), JSON.stringify(await x.counts()), JSON.stringify(x.logs.slice(mk).map(l => l.type + ":" + l.text.slice(0, 200)).filter(t => !/vite/.test(t)))); }
} finally { await browser.close(); }
