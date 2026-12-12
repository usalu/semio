/** 🔬 Names every worker request and reply of one role switch (Viewer then Editor), with guest time per turn. Usage: LAT_APP=2d|3d node pk-role-probe.mjs */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" });
await x.init();
await x.page.addInitScript(() => {
  const P = globalThis.__p = { on: false, t0: 0, log: [] };
  const W = Worker.prototype.postMessage, wk = new WeakSet();
  const name = m => { try { const k = m?.kind ?? "?"; const sub = m?.request?.kind ?? m?.op ?? m?.method ?? m?.name ?? m?.call ?? m?.type ?? ""; const keys = Object.keys(m ?? {}).slice(0, 8).join(","); return `${k}/${typeof sub === "string" ? sub : ""}[${keys}]`; } catch { return "?"; } };
  Worker.prototype.postMessage = function (m, ...a) {
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; if (P.on) { const t = d?.timings ?? {}; P.log.push({ t: Math.round(performance.now() - P.t0), dir: "in", what: name(d), guest: Math.round(Number(t.guestLeftAtEpochMs) - Number(t.guestEnteredAtEpochMs) || 0), replied: Math.round(Number(t.repliedAtEpochMs) - Number(t.postedAtEpochMs) || 0), items: t.copiedItems ?? t.retainedItems ?? null }); } }); }
    if (P.on) P.log.push({ t: Math.round(performance.now() - P.t0), dir: "out", what: name(m), id: String(m?.id ?? m?.requestId ?? "").slice(0, 12) });
    return Reflect.apply(W, this, [m, ...a]);
  };
  globalThis.__p.arm = () => { P.log = []; P.t0 = performance.now(); P.on = true; };
  globalThis.__p.read = () => { P.on = false; return P.log; };
});
try {
  console.log("boot", await x.boot(200000));
  await x.toSummary(); await x.page.waitForTimeout(1500);
  for (let i = 0; i < 2; i++) {
    const to = i % 2 ? "Editor" : "Viewer";
    await x.page.waitForTimeout(1500); await x.page.evaluate(() => __p.arm());
    const t = Date.now(); await x.btn(to).first().click(); await x.until(async () => (await x.isPressed(to)) === true, 20000, 20);
    const wall = Date.now() - t; await x.page.waitForTimeout(2500);
    const log = await x.page.evaluate(() => __p.read());
    console.log(`ROLE ${to} wall ${wall} ms, ${log.length} messages`);
    for (const e of log) console.log(JSON.stringify(e));
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 600)); } finally { await browser.close(); }
