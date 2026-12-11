/** 🔬 Forced layout reads of the shared-border compositor during one pick. Usage: node sb-reads.mjs <outdir> <3d|2d> */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const [out, key = "3d", settle = "4000"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const a = APPS[key], x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  const S = globalThis.__sb = { on: false, commits: [], cur: null, raf: null };
  const wrap = (obj, name, kind) => { const d = Object.getOwnPropertyDescriptor(obj, name); if (!d) return; const f = d.value ?? d.get; const g = function (...args) { if (!S.cur) return f.apply(this, args); const t = performance.now(); const r = f.apply(this, args); const dt = performance.now() - t; S.cur.n++; S.cur.t += dt; if (dt > 1) { S.cur.slow++; S.cur.slowT += dt; } (S.cur.by[kind] ??= { n: 0, t: 0 }).n++; S.cur.by[kind].t += dt; return r; }; Object.defineProperty(obj, name, d.value ? { ...d, value: g } : { ...d, get: g }); };
  wrap(Element.prototype, "getBoundingClientRect", "gBCR"); wrap(window, "getComputedStyle", "gCS"); wrap(HTMLElement.prototype, "offsetWidth", "offW"); wrap(HTMLElement.prototype, "offsetHeight", "offH"); wrap(Element.prototype, "clientWidth", "cW"); wrap(Element.prototype, "scrollWidth", "sW");
  const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = cb => raf(t => { const isSb = /this\.frame = 0/.test(String(cb)) || /commits\+\+/.test(String(cb)); if (!isSb || !S.on) return cb(t); S.cur = { at: Math.round(performance.now()), n: 0, t: 0, slow: 0, slowT: 0, by: {} }; const t0 = performance.now(); try { return cb(t); } finally { S.cur.total = performance.now() - t0; S.commits.push(S.cur); S.cur = null; } });
});
console.log("boot", await x.boot(120000));
await x.toSummary(); await x.page.waitForTimeout(1500); await x.hover(...a.nodeA.at, 1200);
await x.page.evaluate(() => { __sb.on = true; __sb.commits.length = 0; });
await x.page.mouse.down(); await x.page.mouse.up(); await x.page.waitForTimeout(Number(settle));
const r = await x.page.evaluate(() => __sb.commits);
for (const c of r) console.log(JSON.stringify({ at: c.at, total: +c.total.toFixed(1), reads: c.n, readT: +c.t.toFixed(1), slow: c.slow, slowT: +c.slowT.toFixed(1), by: Object.fromEntries(Object.entries(c.by).map(([k, v]) => [k, `${v.n}/${v.t.toFixed(1)}`])) }));
await browser.close();
