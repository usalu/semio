import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const locale = (process.argv[2] ?? "en") as "en" | "de";
const out = join(import.meta.dir, "🗑️generated/probe-window", locale); mkdirSync(out, {recursive: true});
const s = await session(locale, process.argv[3] ?? "http://127.0.0.1:6073/", out);
const {page} = s, {setCell} = workbook(s);
const state = () => page.evaluate(() => [...document.querySelectorAll("[data-tree-window-key]")].filter(e => /history|entry/.test(e.getAttribute("data-tree-window-path") ?? "")).map(e => { const r = e.getBoundingClientRect(); let v: HTMLElement | null = e.parentElement; while (v && !(v.getAttribute("data-slot") === "scroll-area")) v = v.parentElement; const vr = v?.getBoundingClientRect(); return `${(e.getAttribute("data-tree-window-path") ?? "").split("␟").map(p => p.slice(-24)).join(">")} len=${e.getAttribute("data-tree-window-length")}/${e.getAttribute("data-tree-window-total")} off=${e.getAttribute("data-tree-window-offset")} rect=${Math.round(r.top)}+${Math.round(r.height)} viewport=${vr ? Math.round(vr.top) + "+" + Math.round(vr.height) : "none"}`; }));
await page.addInitScript(() => {
  const seen: string[] = []; (window as any).__tw = seen;
  const scan = (v: any, depth = 0): void => { if (!v || typeof v !== "object" || depth > 7) return; if (Array.isArray(v.treeWindows)) { const h = v.treeWindows.filter((r: any) => /history/.test(r.bodyKey)); if (h.length) seen.push(JSON.stringify(h.map((r: any) => [r.nodeKey.split("\u241f").map((p: string) => p.slice(-16)).join(">"), r.open, r.offset, r.rows]))); } for (const k of Object.keys(v)) scan(v[k], depth + 1); };
  const grab = (m: any) => { let s: string | null = null; try { s = typeof m === "string" ? m : JSON.stringify(m); } catch {} if (s && /treeWindows|tree_windows/.test(s) && /history/.test(s)) { const i = s.search(/treeWindows|tree_windows/); seen.push(s.slice(i, i + 900)); } };
  for (const proto of [Worker.prototype, MessagePort.prototype, window as any] as any[]) { const orig = proto.postMessage; if (!orig) continue; proto.postMessage = function (m: any, ...r: any[]) { grab(m); return orig.call(this, m, ...r); }; }
  const f = window.fetch; window.fetch = function (...a: any[]) { try { grab((a[1] as any)?.body); } catch {} return (f as any).apply(this, a); } as any;
});
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await matrix.raiseHistory(page); await page.waitForTimeout(2500);
  await setCell("Calc", "A1", "10"); await page.waitForTimeout(1500);
  console.log("before", JSON.stringify(await state(), null, 1));
  const row = page.locator('[id$="framework.history.entry.1"], [id$="framework.history.entry.3"]').first();
  console.log("row id", await row.getAttribute("id"));
  await row.click(); await page.waitForTimeout(5000);
  console.log("after click", JSON.stringify(await state(), null, 1));
  console.log("requests", JSON.stringify([...new Set(await page.evaluate(() => (window as any).__tw))].slice(-4), null, 1));
  console.log("spawnLog", JSON.stringify(await page.evaluate(() => (window as any).__spawnLog), null, 1));
  console.log("mutation rows", await page.locator('[id*="framework.history.mutation."]').count());
  await s.shot("probe-window");
} catch (e) { console.log("ERR", String(e).slice(0, 400)); await s.shot("err"); }
await s.browser.close().catch(() => undefined);
