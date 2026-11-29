import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.APP ?? "3d"] }; const a = app; const out = "C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/misc1129/cut"; mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  await x.toSummary();
  await x.selectRow(a.rows.element, { group: "Elements" }); const e0 = await x.groupCount("Elements");
  console.log("copy", (await x.runAction("copy", {})).pass);
  console.log("paste", (await x.runAction("paste", {}, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Elements")) === e0 + 1 }, timeout: 120000 })).pass);
  const r = await x.selectRow(a.rows.element2, { group: "Elements" }); console.log("sel", r.ok, JSON.stringify(await x.selection()));
  const e1 = await x.groupCount("Elements"); const mk = x.mark();
  const c = await x.runAction("cut", {}, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Elements")) === e1 - 1 }, timeout: 30000 });
  console.log("cut", JSON.stringify(c), e1, await x.groupCount("Elements"));
  console.log(JSON.stringify(x.logs.slice(mk).map(l => l.type + ":" + l.text.slice(0, 300)).filter(t => !/vite/.test(t))));
  await x.shot("after-cut");
} finally { await browser.close(); }
