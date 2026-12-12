/** 🔬 In-page timeline of one representative action per SLOW cost class (click to first and last DOM mutation, long frames, worker turns with guest time). Usage: LAT_APP=2d|3d node slow-probe.mjs <actions,...> */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx, same } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" });
await x.init();
await x.page.addInitScript(() => {
  const P = globalThis.__p = { on: false, t0: 0, mut: [], loaf: [], turns: [] };
  new MutationObserver(l => { if (P.on) P.mut.push([performance.now() - P.t0, l.length]); }).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
  try { new PerformanceObserver(l => { for (const e of l.getEntries()) if (P.on) P.loaf.push([Math.round(e.startTime - P.t0), Math.round(e.duration), Math.round(e.blockingDuration)]); }).observe({ type: "long-animation-frame", buffered: false }); } catch {}
  const W = Worker.prototype.postMessage, wk = new WeakSet();
  Worker.prototype.postMessage = function (m, ...a) {
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; if (P.on && d?.kind === "result") { const t = d.timings ?? {}; P.turns.push([Math.round(performance.now() - P.t0), Math.round(Number(t.guestLeftAtEpochMs) - Number(t.guestEnteredAtEpochMs) || 0), Math.round(Number(t.repliedAtEpochMs) - Number(t.postedAtEpochMs) || 0)]); } }); }
    return Reflect.apply(W, this, [m, ...a]);
  };
  globalThis.__p.arm = () => { P.mut = []; P.loaf = []; P.turns = []; P.t0 = performance.now(); P.on = true; };
  globalThis.__p.read = () => { P.on = false; const m = P.mut, first = m[0]?.[0] ?? -1; let last = -1; for (const [t] of m) last = t; const big = m.filter(([, n]) => n >= 20).map(([t]) => Math.round(t)); return { first: Math.round(first), last: Math.round(last), bigFirst: big[0] ?? -1, bigLast: big[big.length - 1] ?? -1, mutBatches: m.length, loaf: P.loaf, loafSum: P.loaf.reduce((s, l) => s + l[1], 0), turns: P.turns.length, big: P.turns.filter(t => t[1] >= 20).map(t => t[0] + ':' + t[1]).slice(0, 14).join(' '), guestSum: P.turns.reduce((s, t) => s + t[1], 0), lastTurn: P.turns.at(-1)?.[0] ?? -1, turnSample: P.turns.slice(0, 3) }; };
});
const cdp = await x.context.newCDPSession(x.page); await cdp.send("Profiler.enable"); await cdp.send("Profiler.setSamplingInterval", { interval: 500 });
const top = prof => { const by = new Map(), id = new Map(prof.nodes.map(n => [n.id, n])); const dt = prof.timeDeltas; let tot = 0; prof.samples.forEach((sid, k) => { const n = id.get(sid), f = n.callFrame, key = `${f.functionName || "(anon)"} ${f.url.split("/").slice(-2).join("/")}:${f.lineNumber}`; by.set(key, (by.get(key) ?? 0) + dt[k] / 1000); tot += dt[k] / 1000; }); return { totalMs: Math.round(tot), top: [...by].sort((a, b) => b[1] - a[1]).slice(0, 9).map(([k, v]) => `${Math.round(v)} ${k}`) }; };

const keys = (process.argv[2] ?? "node,element,loadCase,loadNodal,combination,material,section").split(",");
const grp = { node: "Nodes", element: "Elements", region: "Regions", solid: "Solids", support: "Supports", loadCase: "Load Cases", loadNodal: "Load Cases", combination: "Combinations", material: "Materials", section: "Sections" };
try {
  console.log("boot", await x.boot(200000));
  await x.toSummary(); await x.page.waitForTimeout(1500); await x.panel("Artifact", true);
  for (const k of keys) {
    await x.expandGroup(grp[k]); if (grp[k] === "Load Cases") await x.openCases();
    const out = [];
    for (let i = 0; i < 3; i++) {
      const re = i % 2 ? app.rows.node2 : app.rows[k];
      if (i % 2) await x.expandGroup("Nodes"); else await x.expandGroup(grp[k]);
      const row = await x.findRow(i % 2 ? app.rows.node2 : re); if (!row) { out.push("norow"); continue; }
      await row.scrollIntoViewIfNeeded(); await x.page.waitForTimeout(1200);
      await x.page.evaluate(() => { __p.arm(); window.__fx.arm({ sel: { op: "picked" } }); });
      await row.click({ timeout: 8000 }); await x.page.waitForTimeout(1500);
      const r = await x.page.evaluate(() => __p.read()); const sel = await x.page.evaluate(() => window.__fx?.read());
      out.push({ k: i % 2 ? "node2" : k, ms: sel?.fired ? Math.round(sel.ms) : null, first: r.first, last: r.last, turns: r.turns, guest: r.guestSum, big: r.big, loaf: r.loaf.slice(0, 5).map(l => l.join("/")).join(" ") });
    }
    console.log(k, out.map(o => JSON.stringify(o)).join("\n   "));
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 400)); } finally { await browser.close(); }
