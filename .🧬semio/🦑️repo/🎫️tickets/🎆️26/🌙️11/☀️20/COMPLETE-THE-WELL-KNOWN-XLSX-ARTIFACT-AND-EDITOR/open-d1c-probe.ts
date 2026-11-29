import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const s = await session("en", "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/d1c"));
const {page} = s;
const {partIndex, cachedValue, setCell} = workbook(s);
const pubs: string[] = [];
await page.route(/tree-windows/, async route => {
  const res = await route.fetch(); let body = await res.text();
  body = body.replace("reporter?.publish(sourceRef.current, requests, viewportRows);", 'console.log("TWPUB " + JSON.stringify(requests.map(r => r.nodeKey.split("\\u241f").map(x => x.slice(-12)).join(">") + ":" + r.rows)) + " vr=" + viewportRows); reporter?.publish(sourceRef.current, requests, viewportRows);');
  await route.fulfill({response: res, body});
});
page.on("console", m => { if (m.text().startsWith("TWPUB")) pubs.push(m.text().slice(0, 900)); });
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await page.waitForTimeout(3000);
  for (let i = 1; i <= 17; i++) await setCell("Calc", `C${i}`, `=SUM(A1:A3)+${i}`, `=SUM(A1:A3)+${i}`); await setCell("Calc", "A1", "4");
  const sh = await partIndex("xl/worksheets/sheet1.xml"); console.log("SHEET1", sh); pubs.length = 0; const cv = await cachedValue(sh, 0, 1); console.log("CACHED B1", cv);
  console.log(pubs.slice(-14).join("\n"));
  console.log("ITEMS", await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => ((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 20) + ":" + e.getAttribute("aria-expanded")).join(" | ")));
} finally { await s.browser.close(); }
