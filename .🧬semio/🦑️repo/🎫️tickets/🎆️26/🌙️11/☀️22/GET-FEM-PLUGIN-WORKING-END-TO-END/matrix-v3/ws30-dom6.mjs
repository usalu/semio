import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = APPS[process.argv[2] ?? "3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" }); await x.init();
x.page.on("console", m => { if (/error|fault|refus|warn/i.test(m.type() + m.text()) && !/GL Driver/.test(m.text())) console.log("[c]", m.type(), m.text().slice(0, 300)); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
try {
  await x.boot(200000); await x.openWorkbench().catch(() => {});
  await x.panel("Results", true); await sleep(1500);
  const cb = x.page.getByRole("combobox", { name: "Mode", exact: true }).first();
  console.log("choose", JSON.stringify(await x.chooseOption(cb, /Modal/)));
  await sleep(15000); await x.panel("Tasks", true); await sleep(2500); { const t = await x.text(); const k = t.indexOf("Tasks"); console.log("TASKS", JSON.stringify(t.slice(t.lastIndexOf("Tasks") - 50, t.lastIndexOf("Tasks") + 900))); const tr = await x.page.evaluate(() => [...document.querySelectorAll("[id*=task],[id*=job]")].map(e => e.id + ":" + e.textContent.slice(0, 80)).slice(0, 12)); console.log(JSON.stringify(tr)); }
  for (let i = 0; i < 0; i++) { await sleep(20000); const t = await x.text(); const lines = t.split("\n").filter(l => /(Pending|Preparing|Mode \d|Iteration|Residual|Case:|Running|stage|Stage|Previous)/.test(l)); console.log(i * 20 + 20, "s", JSON.stringify(await x.caption()), JSON.stringify(lines.slice(0, 8))); }
} finally { await browser.close(); }
