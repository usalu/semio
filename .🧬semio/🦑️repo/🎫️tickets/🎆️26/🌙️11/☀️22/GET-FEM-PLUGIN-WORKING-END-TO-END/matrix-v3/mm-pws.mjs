import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS["3d"] }; const out = "C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/misc1129/pws"; mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  await x.toSummary(); await x.canvasLayout(); await x.solved(200000);
  const r0 = await x.stable(app.resultsClip), m0 = await x.stable();
  writeFileSync(out + "/r0.png", await x.screenshotBytes(app.resultsClip)); writeFileSync(out + "/m0.png", await x.screenshotBytes());
  await x.drag(...(process.env.D??"500,600,560,650").split(",").map(Number), { n: 8, dt: 120, button: "middle" });
  const m1 = await x.stable(), r1 = await x.stable(app.resultsClip);
  writeFileSync(out + "/r1.png", await x.screenshotBytes(app.resultsClip)); writeFileSync(out + "/m1.png", await x.screenshotBytes());
  console.log(m0, m1, r0, r1);
  await x.page.waitForTimeout(4000); console.log("again", await x.hash(app.resultsClip), await x.hash());
} finally { await browser.close(); }
