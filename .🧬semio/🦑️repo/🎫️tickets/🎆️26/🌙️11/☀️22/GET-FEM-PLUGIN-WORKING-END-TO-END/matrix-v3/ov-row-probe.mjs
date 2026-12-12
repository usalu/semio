/** 🔬 Time of the first visible effect of a role switch: the Tasks-window row (panel open) and the new role surface. Usage: LAT_APP=2d|3d N=3 node ov-row-probe.mjs */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const browser = await chromium.launch(); const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" }); await x.init();
try {
  await x.boot(200000); await x.toSummary(); await x.panel("Tasks", true); await x.page.waitForTimeout(1500);
  await x.page.evaluate(() => { const s = globalThis.__r = { t0: 0, row: null, text: "" }; const tick = () => { if (s.t0 && s.row === null) { const body = document.body.innerText; const m = /RUNNING TASKS\n([\s\S]*?)\nACTORS/i.exec(body); if (m && !/No task is running/i.test(m[1]) && !/mounted-live-visual/.test(m[1])) { s.row = Math.round(performance.now() - s.t0); s.text = m[1].replace(/\s+/g, " ").slice(0, 120); } } requestAnimationFrame(tick); }; tick(); });
  for (let i = 0; i < Number(process.env.N ?? 3) * 2; i++) {
    const to = i % 2 ? "Editor" : "Viewer"; await x.page.waitForTimeout(1500);
    await x.page.evaluate(() => { globalThis.__r.row = null; globalThis.__r.t0 = performance.now(); });
    const t = Date.now(); await x.btn(to).first().click();
    await x.until(async () => (await x.isPressed(to)) === true && (to === "Editor" ? (await x.page.getByRole("button", { name: /^Actions/ }).count()) > 0 : (await x.page.getByRole("tab", { name: "Results" }).count()) === 0), 30000, 20);
    const wall = Date.now() - t; const r = await x.page.evaluate(() => globalThis.__r);
    console.log(`${app.key} ->${to} rowVisible=${r.row}ms newRoleVisible=${wall}ms rowText=${JSON.stringify(r.text)}`);
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 500)); } finally { await browser.close(); }
