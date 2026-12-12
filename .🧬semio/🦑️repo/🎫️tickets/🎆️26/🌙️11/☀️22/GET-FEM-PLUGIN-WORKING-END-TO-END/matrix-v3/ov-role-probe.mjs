/** 🔬 Timeline of one role switch: click, progress row, marks of every phase, new role visible. Usage: LAT_APP=2d|3d EXP_PLAIN=1 N=3 node ov-role-probe.mjs */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const plain = process.env.EXP_PLAIN === "1";
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" });
await x.init();
await x.page.addInitScript(plain => { if (plain) localStorage.setItem("EXP_PLAIN", "1"); else localStorage.removeItem("EXP_PLAIN"); localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "0"); }, plain);
try {
  await x.boot(200000); await x.toSummary(); await x.page.waitForTimeout(1500);
  if (process.env.HIST === "1") { for (let i = 0; i < 6; i++) { await x.editField(app.rows.node, "X", { keys: ["node.x"], value: 5 + i * 0.25, group: "Nodes" }); if (i % 2) { await x.page.mouse.move(...app.wheel); await x.page.keyboard.press("Control+z"); } await x.solved(250000); } await x.toSummary(); }
  await x.page.evaluate(() => { globalThis.__seen = { row: null, t0: 0 }; const tick = () => { const s = globalThis.__seen; if (s.t0 && s.row === null && document.querySelector('[role="progressbar"]')) s.row = Math.round(performance.now() - s.t0); requestAnimationFrame(tick); }; tick(); });
  for (let i = 0; i < Number(process.env.N ?? 3) * 2; i++) {
    const to = i % 2 ? "Editor" : "Viewer";
    await x.page.waitForTimeout(1500);
    await x.page.evaluate(() => { performance.clearMarks(); globalThis.__seen.row = null; globalThis.__seen.t0 = performance.now(); });
    const t = Date.now();
    await x.btn(to).first().click();
    await x.until(async () => (await x.isPressed(to)) === true && (to === "Editor" ? (await x.page.getByRole("button", { name: /^Actions/ }).count()) > 0 : (await x.page.getByRole("tab", { name: "Results" }).count()) === 0), 30000, 20);
    const wall = Date.now() - t; await x.page.waitForTimeout(800);
    const r = await x.page.evaluate(() => ({ row: globalThis.__seen.row, t0: globalThis.__seen.t0, marks: performance.getEntriesByType("mark").filter(m => m.name.startsWith("exp.switch.")).map(m => `${m.name.slice(11)}@${Math.round(m.startTime - globalThis.__seen.t0)}`) }));
    console.log(`${process.env.HIST === "1" ? "HIST " : ""}${plain ? "PLAIN" : "OVERLAP"} ${app.key} ->${to} newRoleVisible=${wall}ms progressRow=${r.row}ms marks: ${r.marks.join(" ")}`);
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 600)); } finally { await browser.close(); }
