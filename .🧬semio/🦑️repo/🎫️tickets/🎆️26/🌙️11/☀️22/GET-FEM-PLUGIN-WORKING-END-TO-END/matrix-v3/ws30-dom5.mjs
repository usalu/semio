import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "2d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
x.page.on("console", m => { if (/error|fault|refus/i.test(m.type()+m.text())) console.log("[c]", m.type(), m.text().slice(0, 400)); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  for (let i=0;i<0;i++){ await sleep(2500); const t = await x.text(); console.log(i, t.match(/(Löser|Solver|Rest|Analys)[^\n]*/g)); }
  await x.setLanguage("English"); await x.panel("Settings", false); await x.panel("Results", true); await sleep(1500);
  await x.panel("Settings", true); await sleep(1500); await x.page.getByRole("tab", { name: "Mesh", exact: true }).click(); await sleep(1500);
  const tg = x.page.locator('[id$="play-mesh.adaptive-enabled.control"]').first(); await tg.click(); await sleep(500);
  for (const [l, v] of [["Target Error (%)", "1"], ["Adaptive Iterations", "2"]]) { const f = x.page.getByRole("spinbutton", { name: l, exact: true }).first(); await f.fill(v); await f.press("Enter"); }
  for (let i = 0; i < 3; i++) { await sleep(12000); const tt = await x.text(); const k = tt.indexOf("Adaptive Passes"); console.log(i, k < 0 ? "none" : tt.slice(k, k + 200).replace(/\n+/g, " | ")); }
await x.page.getByRole("tab", { name: "General", exact: true }).click(); await sleep(1500); await x.page.getByRole("tab", { name: "Mesh", exact: true }).click(); await sleep(2500);
  const t9 = await x.text(); const k9 = t9.indexOf("Adaptive Passes"); console.log("after retab", t9.slice(k9, k9 + 260).replace(/\n+/g, " | ")); const r9 = t9.indexOf("Pending"); console.log(t9.slice(Math.max(0, r9 - 80), r9 + 120).replace(/\n+/g, " | "));
} finally { await browser.close(); }
