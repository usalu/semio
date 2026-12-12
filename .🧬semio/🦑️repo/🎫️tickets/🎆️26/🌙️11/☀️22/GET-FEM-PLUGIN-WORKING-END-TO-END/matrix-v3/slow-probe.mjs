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
const acts = (process.argv[2] ?? "settings,tree-node,step,role").split(",");
const run = async (name, fn) => {
  const out = [];
  for (let i = 0; i < 3; i++) {
    await x.page.waitForTimeout(1500); await x.page.evaluate(() => __p.arm()); await cdp.send('Profiler.start');
    const t = Date.now(); const extra = await fn(i); const wall = Date.now() - t;
    await x.page.waitForTimeout(1500); const r = await x.page.evaluate(() => __p.read()); const sel = await x.page.evaluate(() => window.__fx?.read());
    const prof=(await cdp.send('Profiler.stop')).profile; out.push({ i, wall, ...r, top: top(prof), selUpShown: sel?.fired ? sel.ms : null, extra });
  }
  console.log(name, JSON.stringify(out.map(o => ({ ...o, loaf: o.loaf.slice(0, 6), turnSample: undefined }))));
};
try {
  console.log("boot", await x.boot(200000));
  await x.toSummary(); await x.page.waitForTimeout(1500);
  for (const a of acts) {
    if (a === "settings") await run(a, async i => { if ((await x.isPressed("Settings")) === true) { await x.btn("Settings").first().click(); await x.page.waitForTimeout(1200); await x.page.evaluate(() => __p.arm()); } await x.btn("Settings").first().click(); await x.until(async () => (await x.isPressed("Settings")) === true, 5000, 20); });
    if (a === "history") await run(a, async i => { if ((await x.isPressed("History")) === true) { await x.btn("History").first().click(); await x.page.waitForTimeout(1200); await x.page.evaluate(() => __p.arm()); } await x.btn("History").first().click(); await x.until(async () => (await x.isPressed("History")) === true, 5000, 20); });
    if (a === "tree-node") { await x.panel("Artifact", true); await run(a, async i => { await x.page.evaluate(() => window.__fx.arm({ sel: { op: "picked" } })); const row = await x.findRow(i % 2 ? app.rows.node2 : app.rows.node); await row.click({ timeout: 8000 }); }); }
    if (a === "empty") await run(a, async i => { await x.page.evaluate(() => window.__fx.arm({ sel: { op: "picked" } })); await x.page.mouse.click(...app.empty); });
    if (a === "pick") await run(a, async i => { const at = i % 2 ? app.nodeB.at : app.nodeA.at; await x.hover(...at, 600); await x.page.evaluate(() => { window.__fx.arm({ sel: { op: "picked" } }); __p.arm(); }); await x.page.mouse.down(); await x.page.mouse.up(); });
    if (a === "step") await run(a, async i => { await x.panel("Results", true); const b = x.page.locator('[id$="-play-results.transport.forward"]').first(); await x.page.evaluate(() => __p.arm()); await b.click(); });
    if (a === "role") await run(a, async i => { await x.page.evaluate(() => __p.arm()); await x.btn(i % 2 ? "Editor" : "Viewer").first().click(); await x.until(async () => (await x.isPressed(i % 2 ? "Editor" : "Viewer")) === true, 8000, 20); });
    if (a === "act") { await x.panel("Artifact", true); await run(a, async i => { const t = Date.now(); const r = await x.runAction("addNodalLoad", { "nodeId|node": y => y.refId("Nodes", 1), "dof|direction": app.dim === 2 ? "Ty" : "Tx", "value|force|magnitude": 1000 + i }, {}); await x.page.waitForTimeout(4000); return { ret: r.observed.slice(0, 160), ms: Date.now() - t }; }); }
    if (a === "scan") { await x.panel("Artifact", true); await x.expandGroup("Load Cases"); await x.openCases(); await run(a, async i => { const t = Date.now(); const keys = new Set(); for (const dy of [-9000, 700, 700, 700, 700, 700, 700]) { await x.scrollTree(dy); (await x.rowLoc(/ Load$/).evaluateAll(es => es.map(e => (e.innerText ?? "").replace(/\s+/g, " ").trim()))).forEach(t => keys.add(t)); } return { scanMs: Date.now() - t, keys: keys.size }; }); }
    if (a === "edit") { await x.panel("Artifact", true); const s0 = await x.selectRow(app.rows.node, { group: "Nodes" }); await run(a, async i => { const f = await x.field("Y", ["node.y"]); await x.page.evaluate(() => __p.arm()); const t = Date.now(); await x.setField(f, 2 + (i + 1) * 0.5); const seen = await x.until(async () => { const g = await x.field("Y", ["node.y"]); return same(await x.readField(g), 2 + (i + 1) * 0.5); }, 5000, 20); await x.page.waitForTimeout(3500); return { sel: s0.ok, setMs: Date.now() - t, seen }; }); }
    if (a === "del") { await run(a, async i => { await x.hover(...app.nodeA.at, 300); await x.page.mouse.click(...app.nodeA.at); await x.page.waitForTimeout(1500); await x.page.evaluate(() => __p.arm()); await x.page.keyboard.press("Delete"); await x.page.waitForTimeout(3500); return {}; }); }
    if (a === "poll") await run(a, async i => { const t = Date.now(); for (let k = 0; k < 5; k++) { await x.isPressed("Settings"); } const p1 = (Date.now() - t) / 5; const t2 = Date.now(); for (let k = 0; k < 3; k++) await x.selection(); const p2 = (Date.now() - t2) / 3; const t3 = Date.now(); await x.tabs(); return { isPressedMs: p1, selectionMs: p2, tabsMs: Date.now() - t3 }; });
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 400)); } finally { await browser.close(); }
