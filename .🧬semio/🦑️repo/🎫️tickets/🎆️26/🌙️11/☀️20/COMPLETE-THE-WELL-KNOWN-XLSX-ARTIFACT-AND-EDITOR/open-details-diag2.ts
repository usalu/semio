import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const N = Number(process.env.N ?? "17");
const s = await session("en", "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/details-diag"));
const rows = () => s.page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.getAttribute("aria-expanded")}|${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 22)}`));
const pubs: string[] = [];
await s.page.route(/tree-windows/, async route => {
  const res = await route.fetch(); let body = await res.text();
  body = body.replace("reporter?.publish(sourceRef.current, requests, viewportRows);", 'console.log("TWPUB " + JSON.stringify(requests.map(r => r.nodeKey.split("\\u241f").map(x => x.slice(-6)).join(">") + ":" + r.rows)) + " vr=" + viewportRows); reporter?.publish(sourceRef.current, requests, viewportRows);');
  body = body.replace("const treeWindows = [...pages, ...flattened].slice(0, 128);", 'const treeWindows = [...pages, ...flattened].slice(0, 128); console.log("TWVIEW " + JSON.stringify(treeWindows.map(r => (r.nodeKey.split("\\u241f").map(x => x.slice(-6)).join(">")) + ":" + (r.open === undefined ? "?" : r.open ? "T" : "F") + ":" + r.offset + "+" + r.rows)));');
  await route.fulfill({response: res, body});
});
s.page.on("console", m => { if (m.text().startsWith("TWPUB") || m.text().startsWith("TWVIEW")) pubs.push(m.text().slice(0, 2400)); });
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  const w = workbook(s);
  await s.page.waitForTimeout(3000);
  for (let i = 1; i <= N; i++) await w.setCell("Calc", `C${i}`, `=SUM(A1:A3)+${i}`, `=SUM(A1:A3)+${i}`);
  await w.setCell("Calc", "A1", "4");
  const idx = await w.partIndex("xl/worksheets/sheet1.xml"); pubs.length = 0;
  s.page.on("console", m => { if (/DBGDUMP/.test(m.text())) console.log(m.text()); });
  const dump = (tag: string) => s.page.evaluate((tag) => console.log("DBGDUMP " + tag + " " + JSON.stringify([...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.getAttribute("aria-level")}:${e.getAttribute("aria-posinset")}/${e.getAttribute("aria-setsize")}:${e.getAttribute("aria-expanded")}:${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 18)}:${e.getAttribute("data-tree-window-row")}`))), tag);
  console.log("IDX", idx);
  const cp = w.cachedValue(idx, 0, 1);
  
  console.log("CACHED B1", JSON.stringify(await cp));
  console.log(pubs.slice(-16).join("\n")); console.log("ROWS", JSON.stringify(await rows()));
  console.log("PARTS", JSON.stringify(await w.partIndex("xl/sharedStrings.xml")));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
