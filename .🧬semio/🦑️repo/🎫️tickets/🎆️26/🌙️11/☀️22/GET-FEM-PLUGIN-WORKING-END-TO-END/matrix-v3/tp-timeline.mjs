/** 🔬 Timeline of one tree-row click or results step: enqueued commands, worker turns (guest ms), mutations, first effect. Usage: LAT_APP=2d|3d node tp-timeline.mjs <tree|step|play> */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "2d"] };
const mode = process.argv[2] ?? "tree";
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" });
await x.init();
await x.context.route(/handle-turn-drive/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace(/(const inspected = inspectEncodedAppCommand\(events\);)/, `$1 (globalThis.__enq ??= []).push([performance.now(), inspected.operation ?? inspected.actionId]);`);
  await route.fulfill({ response: r, body: t });
});
await x.page.addInitScript(() => {
  const P = globalThis.__p = { on: false, t0: 0, mut: [], turns: [], loaf: [] };
  new MutationObserver(l => { if (P.on) P.mut.push([performance.now() - P.t0, l.length]); }).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
  try { new PerformanceObserver(l => { for (const e of l.getEntries()) if (P.on) P.loaf.push([Math.round(e.startTime - P.t0), Math.round(e.duration)]); }).observe({ type: "long-animation-frame" }); } catch {}
  const W = Worker.prototype.postMessage, wk = new WeakSet();
  Worker.prototype.postMessage = function (m, ...a) {
    if (P.on) P.turns.push([Math.round(performance.now() - P.t0), "post", m?.kind ?? m?.type ?? "?"]);
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; if (P.on && d?.kind === "result") { const t = d.timings ?? {}; P.turns.push([Math.round(performance.now() - P.t0), "res", Math.round(Number(t.guestLeftAtEpochMs) - Number(t.guestEnteredAtEpochMs) || 0), Math.round(Number(t.repliedAtEpochMs) - Number(t.postedAtEpochMs) || 0)]); } }); }
    return Reflect.apply(W, this, [m, ...a]);
  };
  P.arm = () => { globalThis.__enq = []; P.mut = []; P.turns = []; P.loaf = []; P.t0 = performance.now(); P.on = true; };
});
try {
  console.log("boot", await x.boot(200000));
  await x.toSummary(); await x.page.waitForTimeout(1500);
  let act;
  if (mode === "tree") { await x.panel("Artifact", true); await x.expandGroup("Load Cases"); await x.openCases(); act = async i => { const row = await x.findRow(i % 2 ? app.rows.node : app.rows.loadCase); if (i % 2) { await x.expandGroup("Nodes"); } await row.scrollIntoViewIfNeeded(); await x.page.evaluate(() => { __p.arm(); window.__fx.arm({ sel: { op: "picked" } }); }); await row.click(); }; }
  else { await x.panel("Results", true); const id = mode === "play" ? "play" : "forward"; act = async i => { const b = x.page.locator(`[id$="-play-results.transport.${id}"]`).first(); await x.page.evaluate(() => { __p.arm(); window.__fx.arm({ drew: true }); }); await b.click(); if (mode === "play") { await x.page.waitForTimeout(1500); await b.click(); } }; }
  for (let i = 0; i < 4; i++) {
    await x.page.waitForTimeout(2000); await act(i); await x.page.waitForTimeout(2500);
    const r = await x.page.evaluate(() => ({ p: __p.turns, m: __p.mut, l: __p.loaf, e: globalThis.__enq, fx: window.__fx.read() }));
    if (i < 2) continue;
    console.log("RUN", i, "fx", JSON.stringify(r.fx).slice(0, 200));
    console.log("enq", r.e.map(([t, k]) => `${k}`).reduce((a, k) => (a[k] = (a[k] ?? 0) + 1, a), {}), JSON.stringify(r.e.slice(0, 4).map(([t, k]) => [Math.round(t - (r.p[0]?.[0] ?? 0)), k])));
    console.log("turns", r.p.filter(t => t[1] === "res").length, "res; big:", r.p.filter(t => t[1] === "res" && t[2] >= 8).map(t => `${t[0]}:${t[2]}`).join(" "));
    console.log("posts", JSON.stringify(r.p.filter(t => t[1] === "post").reduce((a, t) => (a[t[2]] = (a[t[2]] ?? 0) + 1, a), {})));
    console.log("mutBig", r.m.filter(([, n]) => n >= 8).map(([t, n]) => `${Math.round(t)}:${n}`).join(" "));
    console.log("loaf", JSON.stringify(r.l));
    const res = r.p.filter(t => t[1] === "res"); console.log("res timeline (t:guest)", res.map(t => `${t[0]}:${t[2]}`).join(" "));
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 400)); } finally { await browser.close(); }
