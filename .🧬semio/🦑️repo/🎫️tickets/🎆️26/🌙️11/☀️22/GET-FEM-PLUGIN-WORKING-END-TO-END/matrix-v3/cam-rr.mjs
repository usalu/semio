/** 🔬 Which React components render (with time) during a drag gesture and its aftermath. Usage: node cam-rr.mjs <outdir> <3d|2d> [settleMs] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const [out, key = "3d", settle = "2500"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key], x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  globalThis.__rr = [];
  const name = f => { const t = f.type; return t ? (t.displayName || t.name || (t.type && (t.type.displayName || t.type.name)) || (t.render && t.render.name) || (typeof t === "string" ? t : "?")) : "?"; };
  const hook = { renderers: new Map(), supportsFiber: true, inject(r) { const id = this.renderers.size + 1; this.renderers.set(id, r); return id; }, onCommitFiberUnmount() {}, onPostCommitFiberRoot() {}, checkDCE() {},
    onCommitFiberRoot(id, root) {
      const agg = new Map(), trig = new Set(); const t0 = performance.now();
      const rs = root.current.actualStartTime; const walk = f => { for (let n = f; n; n = n.sibling) { if (n.flags & 1 && n.actualStartTime >= rs && typeof n.type !== "string") { const k = name(n); const e = agg.get(k) ?? { n: 0, self: 0 }; if (n.alternate && n.alternate.memoizedProps === n.memoizedProps) { if (/^(CanvasImpl|Panel|Pane|ModeDockStack)$/.test(k)) { const d = []; let a = n.memoizedState, b = n.alternate.memoizedState, i = 0; while (a && b) { if (a.memoizedState !== b.memoizedState) { let v; try { v = JSON.stringify(a.memoizedState)?.slice(0, 80) + " <- " + JSON.stringify(b.memoizedState)?.slice(0, 80); } catch { v = typeof a.memoizedState; } d.push(`h${i}:${v}`); } a = a.next; b = b.next; i++; } trig.add(k + "{" + d.join("|") + "}"); } trig.add(k + (n.memoizedState && n.alternate.memoizedState !== n.memoizedState ? "[state]" : "[ctx]")); } e.n++; e.self += n.actualDuration - (n.child ? (() => { let s = 0; for (let c = n.child; c; c = c.sibling) s += c.actualDuration || 0; return s; })() : 0); agg.set(k, e); } if (n.child) walk(n.child); } };
      walk(root.current.child);
      globalThis.__rr.push({ trig: [...trig].slice(0, 12), t: Math.round(t0), total: Math.round(root.current.actualDuration), top: [...agg].sort((p, q) => q[1].n - p[1].n).slice(0, 14).map(([k, v]) => `${k}x${v.n}:${v.self.toFixed(1)}`) });
    } };
  Object.defineProperty(globalThis, "__REACT_DEVTOOLS_GLOBAL_HOOK__", { value: hook, configurable: true });
  globalThis.__marks = [];
});
await x.boot(300000);
const from = a.kind === "editor" ? [a.empty[0] - 100, a.empty[1] + 250] : [500, 600];
await x.page.evaluate(() => { globalThis.__rr.length = 0; });
await x.page.evaluate(() => globalThis.__marks.push(["press", Math.round(performance.now())]));
const m = await x.gesture(from, [120, 0], { button: "left", n: 8, dt: 100 });
await x.page.evaluate(() => globalThis.__marks.push(["released", Math.round(performance.now())]));
await x.page.waitForTimeout(Number(settle));
const rr = await x.page.evaluate(() => ({ marks: globalThis.__marks, rr: globalThis.__rr }));
console.log(JSON.stringify(rr.marks)); for (const r of rr.rr) if (r.top.length) console.log(r.t, r.total, "TRIG", r.trig.join(" "));
await browser.close();
