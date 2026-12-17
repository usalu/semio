import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { HOUSE_SOLVE_WAIT_MS } from "./budgets.mjs";
const app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const faults = []; const t0 = Date.now(); const stamp = () => Math.round((Date.now() - t0) / 1000) + "s";
x.page.on("console", m => { const t = m.text(); if (/render fault|4097|Credits \{|fixed-capacity|ui\.scene|scene-resource|exhaust/i.test(t) && !/g3d-probe/.test(t)) faults.push(`${stamp()} ${t.slice(0, 260)}`); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
const draw = async (clip, tag) => { const a = await x.analyze(clip, "r+g+b<520"); const share = a.n / (a.width * a.height); console.log(tag, "dark pixels", a.n, share.toFixed(4)); return share; };
try {
  await x.boot(300000); await x.openWorkbench().catch(() => {});
  const before = { model: await draw(app.modelClip, "demo model"), results: await draw(app.resultsClip, "demo results") };
  const r = await x.runAction("setActiveExample", { "example|exampleId|id": "House" }, { timeout: 120000 }); console.log("house loaded", r.pass, stamp());
  const solved = await x.solved(HOUSE_SOLVE_WAIT_MS, { fresh: 60000 }); console.log("house solved after ms", solved, JSON.stringify(await x.caption()));
  let waited = 0; for (; waited < 300000; waited += 10000) { await sleep(10000); const a = await x.analyze(app.resultsClip, "r+g+b<520"); const share = a.n / (a.width * a.height); console.log("results share", share.toFixed(4), "at +" + (waited / 1000 + 10) + "s"); if (share > 0.012) break; }
  await x.page.screenshot({ path: "../🗑️generated/ws30/house-surface.png" });
  const after = { model: await draw(app.modelClip, "house model"), results: await draw(app.resultsClip, "house results") };
  console.log("counts", JSON.stringify(await x.counts()));
  console.log("faults", faults.length); for (const f of faults.slice(0, 12)) console.log(" ", f);
  console.log("VERDICT", faults.length === 0 && after.model > 0.002 && after.results > 0.002 ? "PASS" : "FAIL", JSON.stringify({ before, after }));
} finally { await browser.close(); }
