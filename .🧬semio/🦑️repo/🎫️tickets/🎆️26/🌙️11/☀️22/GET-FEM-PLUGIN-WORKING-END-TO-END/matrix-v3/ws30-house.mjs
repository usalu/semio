import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
const sleep = ms => new Promise(r => setTimeout(r, ms));
x.page.on("console", m => { if (/stock|fault|exhaust|budget|refus/i.test(m.text()) && !/probe/.test(m.text())) console.log("[c]", Math.round((Date.now() - t0) / 1000) + "s", m.text().slice(0, 240)); });
let t0 = Date.now();
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  t0 = Date.now(); const r = await x.runAction("setActiveExample", { "example|exampleId|id": "House" }, { timeout: 120000 });
  console.log("loaded", Math.round((Date.now() - t0) / 1000), "s", r.pass, String(r.observed).slice(0, 160));
  const limit = Number(process.argv[2] ?? 1500) * 1000; let last = "", sawPending = false;
  while (Date.now() - t0 < limit) { const c = await x.caption(); if (c !== last) { console.log(Math.round((Date.now() - t0) / 1000) + "s", JSON.stringify(c)); last = c; } if (/Pending|Solving|Preparing|Updating/.test(c)) sawPending = true; if (sawPending && /^(Case: |Converged|Mode \d)/.test(c)) { console.log("SOLVED at", Math.round((Date.now() - t0) / 1000), "s"); break; } await sleep(3000); }
} finally { await browser.close(); }
