/** 🔬 Cold boot timeline of a fresh browser context: nodes, model view, results caption and window panes every 5 s. Usage: node rs-boot3d-probe.mjs <3d|2d> [maxSeconds] */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const key = process.argv[2] ?? "3d"; const max = Number(process.argv[3] ?? 420);
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out: "/tmp", shots: "/tmp" }); await x.init();
const T0 = Date.now(); const note = s => console.log(`${((Date.now() - T0) / 1000).toFixed(0)}s ${s}`);
x.page.on("console", m => { if (/error|panic|refused|stall|fault/i.test(m.text()) && !/\[DEBUG\]/.test(m.text())) note("CONSOLE " + m.type() + " " + m.text().slice(0, 240)); });
await x.page.goto(x.app.url, { waitUntil: "domcontentloaded" }).catch(e => note("goto " + e.message));
let last = "";
while (Date.now() - T0 < max * 1000) {
  const b = await x.bootState().catch(e => ({ ready: false, detail: "err " + e.message.slice(0, 80) }));
  const panes = await x.page.locator('[aria-label="Model view"],[aria-label="Results view"],[aria-label="Structure view"]').count().catch(() => -1);
  const line = `${b.detail} panes=${panes}`; if (line !== last) { note(line); last = line; }
  if (b.ready) { note("READY"); break; }
  await new Promise(r => setTimeout(r, 5000));
}
await browser.close();
