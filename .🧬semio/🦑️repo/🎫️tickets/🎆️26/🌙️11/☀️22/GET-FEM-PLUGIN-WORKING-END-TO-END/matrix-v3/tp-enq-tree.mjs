/** 🔬 Who enqueues each command page of a warm pick: rewrites the served turn-dispatch module to record a stack per command-page enqueue. Usage: node enq-who.mjs <2d|3d> */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat5/", import.meta.url));
const a = APPS[process.argv[2] ?? "2d"]; const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: out }); await x.init();
await x.context.route(/handle-turn-drive/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace(/(const inspected = inspectEncodedAppCommand\(events\);)/, `$1 (globalThis.__enq ??= []).push([performance.now(), JSON.stringify(inspected, (k, v) => typeof v === "bigint" ? String(v) : v instanceof Uint8Array ? "bytes" + v.length : v).slice(0, 300), String(dispatch && JSON.stringify(dispatch, (k, v) => typeof v === "bigint" ? String(v) : v)).slice(0, 200)]);`);
  await route.fulfill({ response: r, body: t });
});
console.log("boot", await x.boot(150000)); await x.toSummary(); await x.page.waitForTimeout(1500);
await x.panel("Artifact", true); await x.expandGroup("Nodes");
for (const nm of ["A", "B", "C"]) {
  await x.page.evaluate(() => { globalThis.__enq = []; globalThis.__t0 = performance.now(); });
  const row = await x.findRow(nm === "B" ? a.rows.node2 : a.rows.node); await row.click(); await x.page.waitForTimeout(2500);
  const enq = await x.page.evaluate(() => globalThis.__enq.map(([t, k, s]) => [Math.round(t - globalThis.__t0), k, s]));
  if (nm === "C") for (const [t, k, s2] of enq) console.log(`@${t} ${k} dispatch=${s2}`);
}
await browser.close();
