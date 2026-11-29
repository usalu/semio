import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS["3d"] }; const out = "C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/misc1129/io"; mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  await x.toSummary();
  console.log("open", await x.openPalette());
  const names = await x.modelPanel().getByRole("button").allInnerTexts(); console.log(JSON.stringify(names));
  await x.shot("palette");
  const mark = x.mark();
  const dl = x.page.waitForEvent("download", { timeout: 20000 }).catch(() => null);
  const r = await x.runAction("exportDocument", {}); console.log("run", JSON.stringify(r).slice(0, 400));
  console.log("dl", !!(await dl));
  console.log(JSON.stringify(x.logs.slice(mark).map(l => l.type + ":" + l.text.slice(0, 3000)).filter(t => !/vite/.test(t))));
  console.log(JSON.stringify(await x.page.getByRole("alert").allInnerTexts()));
} finally { await browser.close(); }
