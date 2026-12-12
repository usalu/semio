/** 🔬 React update origins of a warm pick: which components re-render by their own state/context (not by a parent) per commit, plus the counted re-rendered rows. Usage: node rr-origin.mjs <outfile> <3d|2d> */
import { chromium } from "playwright";
import { writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const [outf, key = "3d"] = process.argv.slice(2); const out = outf.replace(/[^/\\]*$/, "");
const browser = await chromium.launch({ headless: true });
const a = APPS[key], x = new Ctx(a, browser, { out, shots: out }); await x.init();
await x.page.addInitScript(() => {
  globalThis.__rr = []; globalThis.__rrOn = false;
  const name = f => { const t = f.type; return t ? (t.displayName || t.name || (t.type && (t.type.displayName || t.type.name)) || (t.render && t.render.name) || (typeof t === "string" ? t : "?")) : "?"; };
  const domId = f => { for (let n = f.return; n; n = n.return) if (typeof n.type === "string" && n.stateNode?.id) return n.stateNode.id.slice(0, 50); return ""; };
  const hook = { renderers: new Map(), supportsFiber: true, inject(r) { const id = this.renderers.size + 1; this.renderers.set(id, r); return id; }, onCommitFiberUnmount() {}, onPostCommitFiberRoot() {}, checkDCE() {},
    onCommitFiberRoot(id, root) {
      if (!globalThis.__rrOn) return; globalThis.__why = []; const rs = root.current.actualStartTime; const origins = new Map(); const cnt = new Map();
      const walk = f => { for (let n = f; n; n = n.sibling) { if (n.flags & 1 && n.actualStartTime >= rs && typeof n.type !== "string") { const k = name(n); if (/TreeDataItemView/.test(k) && n.alternate) { const A = n.alternate.memoizedProps, B = n.memoizedProps; const ks = A && B ? Object.keys(B).filter(q => !Object.is(A[q], B[q])) : ["?"]; const dep = []; for (let d = n.dependencies?.firstContext; d; d = d.next) dep.push((d.context.displayName ?? d.context._currentValue?.constructor?.name ?? "ctx") + (Object.is(d.memoizedValue, d.context._currentValue) ? "" : "")); const chg = []; { let d1 = n.dependencies?.firstContext, d0 = n.alternate.dependencies?.firstContext; while (d1 && d0) { if (!Object.is(d1.memoizedValue, d0.memoizedValue)) { const v = d1.memoizedValue; chg.push(v && typeof v === "object" ? Object.keys(v).slice(0, 4).join("/") : typeof v); } d1 = d1.next; d0 = d0.next; } } (globalThis.__why ??= []).push((ks.join("+") || "none") + (chg.length ? "[ctx " + chg.join("|") + "]" : "")); } cnt.set(k, (cnt.get(k) ?? 0) + 1); if (n.alternate && n.alternate.memoizedProps === n.memoizedProps) { const ch = []; for (let p = n.return, i = 0; p && i < 4; p = p.return) if (typeof p.type !== "string") { ch.push(name(p)); i++; } const kk = `${k} <- ${ch.join(" < ")} [#${domId(n)}] ${n.memoizedState !== n.alternate.memoizedState ? "state" : "ctx"}`; origins.set(kk, (origins.get(kk) ?? 0) + 1); } } if (n.child) walk(n.child); } };
      walk(root.current.child);
      globalThis.__rr.push({  t: Math.round(performance.now()), total: Math.round(root.current.actualDuration), origins: [...origins], why: Object.entries((globalThis.__why ?? []).reduce((m, k) => (m[k] = (m[k] ?? 0) + 1, m), {})).map(([k, v]) => k + "x" + v).join(","), big: [...cnt].filter(([, v]) => v >= 8).sort((p, q) => q[1] - p[1]).slice(0, 6).map(([k, v]) => k + "x" + v) });
    } };
  Object.defineProperty(globalThis, "__REACT_DEVTOOLS_GLOBAL_HOOK__", { value: hook, configurable: true });
  addEventListener("pointerdown", () => { if (globalThis.__rrOn) globalThis.__rrDown = Math.round(performance.now()); }, true);
});
console.log("boot", await x.boot(150000)); await x.toSummary(); await x.page.waitForTimeout(1500);
let res = "";
for (const [nm, at] of [["A", a.nodeA.at], ["B", a.nodeB.at], ["A", a.nodeA.at]]) {
  await x.hover(...at, 1200);
  await x.page.evaluate(() => { globalThis.__rr.length = 0; globalThis.__rrOn = true; });
  await x.page.mouse.down(); await x.page.mouse.up(); await x.page.waitForTimeout(3500);
  const { rr, down } = await x.page.evaluate(() => { globalThis.__rrOn = false; return { rr: globalThis.__rr, down: globalThis.__rrDown }; });
  res += `\n=== pick ${nm} (t=ms after pointerdown)\n` + rr.map(r => `t=${r.t - down} total=${r.total}ms why=${r.why} big=${r.big.join(",")}\n` + r.origins.map(([k, v]) => `    origin x${v} ${k}`).join("\n")).join("\n");
}
writeFileSync(outf, res); await browser.close();
