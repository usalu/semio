/** 🔬 Drag latency profile: pointer events and guest command enqueues on one page clock, plus the first selection effect after release. Usage: node dg-probe.mjs <2d|3d> <marquee|lasso|gumball> [quick] */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/dg/", import.meta.url));
const [dim = "2d", kind = "marquee", mode = "real"] = process.argv.slice(2);
const a = APPS[dim]; const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: out }); await x.init();
await x.context.route(/handle-turn-drive/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace(/(const inspected = inspectEncodedAppCommand\(events\);)/, `$1 (globalThis.__enq ??= []).push([performance.now(), JSON.stringify(inspected, (k, v) => typeof v === "bigint" ? String(v) : v instanceof Uint8Array ? "bytes" + v.length : v).slice(0, 120)]);`);
  await route.fulfill({ response: r, body: t });
});
console.log("boot", await x.boot(180000)); await x.toSummary(); await x.page.waitForTimeout(1500);
if (dim === "2d") { await x.utilsOpen(); await x.util(kind === "lasso" ? "Lasso Select" : kind === "gumball" ? "Transform" : "Marquee Select"); }
await x.page.evaluate(() => { globalThis.__ev = []; for (const t of ["pointerdown", "pointermove", "pointerup"]) window.addEventListener(t, e => globalThis.__ev.push([performance.now(), t]), true); });
const [x0, y0, x1, y1] = a.marquee; const pts = kind === "lasso" ? a.lasso : null;
await x.hover(x0, y0, 800);
await x.page.evaluate(() => { globalThis.__enq = []; globalThis.__ev = []; globalThis.__t0 = performance.now(); });
const m = x.page.mouse; const n = 12, dt = mode === "quick" ? 16 : 40;
if (dim === "3d") await x.page.keyboard.down("Shift");
await m.down();
if (pts) { for (const p of pts.slice(1)) { await m.move(p[0], p[1], { steps: 3 }); await x.page.waitForTimeout(dt); } }
else for (let i = 1; i <= n; i++) { await m.move(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n); await x.page.waitForTimeout(dt); }
await x.fxArm({ sel: { op: "gte", n: 2 } }, {}); await m.up();
if (dim === "3d") await x.page.keyboard.up("Shift");
const r = await x.fxWait(8000).catch(e => ({ err: String(e) })); await x.page.waitForTimeout(2500);
const ev = await x.page.evaluate(() => ({ ev: globalThis.__ev.map(([t, k]) => [Math.round(t - globalThis.__t0), k]), enq: (globalThis.__enq ?? []).map(([t, k]) => [Math.round(t - globalThis.__t0), k]) }));
const up = ev.ev.find(e => e[1] === "pointerup")?.[0];
console.log(JSON.stringify({ dim, kind, mode, effect: r, upAt: up, nMoves: ev.ev.filter(e => e[1] === "pointermove").length, enq: ev.enq }, null, 0));
await browser.close();
