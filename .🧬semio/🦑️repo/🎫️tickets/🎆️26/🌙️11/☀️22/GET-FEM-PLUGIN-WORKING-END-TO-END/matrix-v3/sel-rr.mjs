/** 🔬 React render attribution of one selection pick. Usage: node sel-rr.mjs <outdir> <3d|2d> [settleMs] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const [out, key = "3d", settle = "4000"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key], x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  globalThis.__rr = [];
  const name = f => { const t = f.type; return t ? (t.displayName || t.name || (t.type && (t.type.displayName || t.type.name)) || (t.render && t.render.name) || (typeof t === "string" ? t : "?")) : "?"; };
  const hook = { renderers: new Map(), supportsFiber: true, inject(r) { const id = this.renderers.size + 1; this.renderers.set(id, r); return id; }, onCommitFiberUnmount() {}, onPostCommitFiberRoot() {}, checkDCE() {},
    onCommitFiberRoot(id, root) {
      const agg = new Map(); const t0 = performance.now(); const rs = root.current.actualStartTime;
      const walk = f => { for (let n = f; n; n = n.sibling) { if (n.flags & 1 && n.actualStartTime >= rs && typeof n.type !== "string") { const k = name(n); const e = agg.get(k) ?? { n: 0, self: 0, same: 0, state: 0, ctx: 0 }; if (n.alternate && n.alternate.memoizedProps === n.memoizedProps) { e.same++; if (n.memoizedState !== n.alternate.memoizedState) e.state++; else e.ctx++; } if (k === 'FrameworkOsShellInner' && n.alternate) { const d = []; let a = n.memoizedState, b = n.alternate.memoizedState, i = 0; const types = n._debugHookTypes ?? []; while (a && b) { if (a.memoizedState !== b.memoizedState && /State|External/.test(types[i])) { let v; try { const A = a.memoizedState, B = b.memoizedState; const diff = (o, q, dep) => { if (!o || !q || typeof o !== 'object' || typeof q !== 'object') return typeof o; const ks = [...new Set([...Object.keys(o), ...Object.keys(q)])].filter(z => o[z] !== q[z]); return '{' + ks.slice(0, 8).map(z => z + (dep > 0 ? diff(o[z], q[z], dep - 1) : '')).join(',') + '}'; }; d.push('h' + i + ':' + types[i] + ' ' + diff(A, B, types[i] === 'useState' && A && A.memoizedState === undefined && Array.isArray(A) ? 5 : 1)); } catch {} try { v = typeof a.memoizedState === 'object' && a.memoizedState ? Object.keys(a.memoizedState).slice(0, 6).join(',') + ' ' + JSON.stringify(a.memoizedState, (kk, vv) => typeof vv === 'bigint' ? String(vv) : vv)?.slice(0, 400) : String(a.memoizedState).slice(0, 60); } catch { v = typeof a.memoizedState; } d.push(v); } a = a.next; b = b.next; i++; } (globalThis.__shell ??= []).push(d); } let s = 0; for (let c = n.child; c; c = c.sibling) s += c.actualDuration || 0; e.n++; e.self += n.actualDuration - s; agg.set(k, e); } if (n.child) walk(n.child); } };
      walk(root.current.child);
      globalThis.__rr.push({ t: Math.round(t0), total: Math.round(root.current.actualDuration), top: [...agg].sort((p, q) => q[1].self - p[1].self).slice(0, 22).map(([k, v]) => `${k} x${v.n} self=${v.self.toFixed(1)} sameProps=${v.same}(state ${v.state}, ctx ${v.ctx})`) });
    } };
  Object.defineProperty(globalThis, "__REACT_DEVTOOLS_GLOBAL_HOOK__", { value: hook, configurable: true });
});
x.page.on("pageerror", e => console.log("PAGEERROR", String(e).slice(0, 300))); x.page.on("console", m => { if (m.type() === "error") console.log("CONSOLE", m.text().slice(0, 300)); });
console.log("boot", await x.boot(120000));
await x.toSummary(); await x.page.waitForTimeout(1500);
await x.hover(...a.nodeA.at, 1200);
await x.page.evaluate(() => { globalThis.__rr.length = 0; });
await x.page.mouse.down(); await x.page.mouse.up();
await x.page.waitForTimeout(Number(settle));
const rr = await x.page.evaluate(() => globalThis.__rr);
console.log('SHELL', JSON.stringify(await x.page.evaluate(() => globalThis.__shell), null, 1)); for (const r of rr) if (r.top.length) console.log("commit@", r.t, "total", r.total, "\n  " + r.top.join("\n  "));
await browser.close();
