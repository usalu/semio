/** 🔬 Who requests the ui refreshes around one tree-row click (stack per request). Usage: LAT_APP=2d|3d node tp-refresh-who.mjs */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.env.LAT_APP ?? "2d"] };
const browser = await chromium.launch(); const x = new Ctx(app, browser, { out: "/tmp", shots: "/tmp" }); await x.init();
await x.context.route(/contributions-refresh/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace(/uiRefreshLaneRef\.current!?\.request\(\{ session: nextSession,/, "(globalThis.__rw ??= []).push([performance.now(), JSON.stringify(scopeArg).slice(0, 220), new Error().stack.split('\\n').slice(2, 9).map(l => l.trim().replace(/\\(?[^ ()]*\\/([^/ ]*\\/[^/ ]+:\\d+:\\d+)\\)?$/, '($1)').replace(/^at /, '')).join(' < ')]) && uiRefreshLaneRef.current.request({ session: nextSession,");
  await route.fulfill({ response: r, body: t });
});
try {
  console.log("boot", await x.boot(200000)); await x.toSummary(); await x.page.waitForTimeout(1500); await x.panel("Artifact", true); await x.expandGroup("Nodes"); await x.expandGroup("Load Cases"); await x.openCases();
  for (let i = 0; i < 3; i++) {
    const row = await x.findRow(i % 2 ? app.rows.node : app.rows.loadCase); await row.scrollIntoViewIfNeeded(); await x.page.waitForTimeout(1500);
    await x.page.evaluate(() => { globalThis.__rw = []; globalThis.__t0 = performance.now(); if (!globalThis.__ev) { globalThis.__ev = 1; for (const k of ["pointermove", "pointerdown", "pointerup", "click"]) addEventListener(k, () => globalThis.__rw.push([performance.now(), k]), true); } performance.clearMeasures(); });
    await row.click(); await x.page.waitForTimeout(2500);
    const rw = await x.page.evaluate(() => [...globalThis.__rw.map(([t, a, b]) => [Math.round(t - globalThis.__t0), a, b]), ...performance.getEntriesByType("measure").filter(m => /refresh$|invoke$|refresh.guest/.test(m.name)).map(m => [Math.round(m.startTime - globalThis.__t0), "HOP " + m.name, Math.round(m.duration)])].sort((a, b) => a[0] - b[0]));
    if (i === 2) for (const r of rw) console.log(r[0], r[1], String(r[2] ?? "").slice(0, 3000));
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 400)); } finally { await browser.close(); }
