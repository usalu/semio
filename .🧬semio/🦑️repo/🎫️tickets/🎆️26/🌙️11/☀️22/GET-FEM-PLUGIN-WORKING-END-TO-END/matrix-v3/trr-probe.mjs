/** 🔬 Row reuse hit rate and scope churn of a warm 3D/2D pick: rewrites the served reuse module to log per walk. Usage: node trr-probe.mjs <2d|3d> */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat5/", import.meta.url));
const a = APPS[process.argv[2] ?? "3d"]; const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: out }); await x.init();
await x.context.route(/tree-row-reuse/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace(/export function beginTreeWalkV1\(reuse, scope\) \{/, `export function beginTreeWalkV1(reuse, scope) { const why = scope.map((v, i) => Object.is(v, reuse.scope[i]) ? "" : i).filter(v => v !== "").join(","); globalThis.__trrWhy = why;`);
  t = t.replace(/export function endTreeWalkV1\(reuse\) \{/, `export function endTreeWalkV1(reuse) { (globalThis.__trr ??= []).push([Math.round(performance.now()), reuse.rows.size, reuse.hits, reuse.misses, globalThis.__trrWhy]);`);
  await route.fulfill({ response: r, body: t });
});
console.log("boot", await x.boot(150000)); await x.toSummary(); await x.page.waitForTimeout(1500);
for (const [nm, at] of [["A", a.nodeA.at], ["B", a.nodeB.at]]) {
  await x.hover(...at, 1200);
  await x.page.evaluate(() => { globalThis.__trr = []; globalThis.__t0 = performance.now(); });
  await x.page.mouse.down(); await x.page.mouse.up(); await x.page.waitForTimeout(3000);
  const rows = await x.page.evaluate(() => globalThis.__trr.map(r => [Math.round(r[0] - globalThis.__t0), ...r.slice(1)].join(" ")));
  if (nm === "B") console.log("t rows hits misses scopeDiffIdx\n" + rows.join("\n"));
}
await browser.close();
