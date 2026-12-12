/** 🔬 The view context of every command of a warm pick, per command: prints which fields differ between consecutive commands. Usage: node view-bytes-probe.mjs <2d|3d> */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat5/", import.meta.url));
const a = APPS[process.argv[2] ?? "2d"]; const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: out }); await x.init();
await x.context.route(/invocation-frames/, async route => {
  const r = await route.fetch(); let t = await r.text();
  t = t.replace("const wire = hopTrace.time(\"encode\", hopDetail, () => ({ command: encodePackValue(command), view: admitCrossingViewContext(`${invocationKind} ${String(actionId)}`, viewState) }));", "const wire = hopTrace.time(\"encode\", hopDetail, () => ({ command: encodePackValue(command), view: admitCrossingViewContext(`${invocationKind} ${String(actionId)}`, viewState) })); (globalThis.__vs ??= []).push([String(actionId) + '|' + invocationKind + '|' + JSON.stringify(invocationRecord?.address).slice(0, 200), JSON.stringify(viewState, (k, v) => typeof v === 'bigint' ? String(v) : v)]);");
  await route.fulfill({ response: r, body: t });
});
console.log("boot", await x.boot(150000)); await x.toSummary(); await x.page.waitForTimeout(1500);
const rows = [];
for (const [nm, at] of [["A", a.nodeA.at], ["B", a.nodeB.at], ["A", a.nodeA.at], ["B", a.nodeB.at]]) {
  await x.hover(...at, 1200);
  await x.page.evaluate(() => { globalThis.__vs = []; });
  await x.page.mouse.down(); await x.page.mouse.up(); await x.page.waitForTimeout(2500);
  rows.push(...(await x.page.evaluate(() => globalThis.__vs)).map(([id, json]) => [nm, id, json]));
}
const flat = (v, p = "", o = {}) => { if (v && typeof v === "object") for (const [k, w] of Object.entries(v)) flat(w, p ? `${p}.${k}` : k, o); else o[p] = JSON.stringify(v); return o; };
let prev = null;
for (const [nm, id, json] of rows) {
  const cur = flat(JSON.parse(json)); const keys = new Set([...Object.keys(cur), ...Object.keys(prev ?? {})]);
  const diff = [...keys].filter(k => !prev || cur[k] !== prev[k]).map(k => `${k}: ${String(prev?.[k]).slice(0, 80)} -> ${String(cur[k]).slice(0, 80)}`);
  console.log(`${nm} ${id} bytes=${json.length} diff=${prev ? diff.length : "first"}`); for (const d of prev ? diff.slice(0, 12) : []) console.log("   ", d);
  prev = cur;
}
await page_dump(); await browser.close();
async function page_dump() { const fs = await import("node:fs"); fs.writeFileSync(out + "view2d.json", rows[1][2]); }
