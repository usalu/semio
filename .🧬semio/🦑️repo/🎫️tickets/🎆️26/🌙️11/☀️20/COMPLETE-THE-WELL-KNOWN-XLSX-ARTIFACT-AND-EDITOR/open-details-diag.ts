import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const s = await session("en", "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/details-diag"));
const rows = () => s.page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.getAttribute("aria-expanded")}|${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 28)}|${e.id.slice(-40)}`));
try {
  await s.boot();
  const r = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  console.log("OPEN", JSON.stringify(r.notes));
  const w = workbook(s);
  await s.page.waitForTimeout(3000);
  console.log("ROWS0", JSON.stringify(await rows()));
  for (const f of ["xl/sharedStrings.xml", "xl/workbook.xml", "xl/worksheets/sheet1.xml"]) console.log("IDX", f, await w.partIndex(f));
  console.log("ROWSE", JSON.stringify(await rows()));
  const idx = await w.partIndex("xl/worksheets/sheet1.xml");
  for (const [r, c] of [[0, 1], [0, 2]]) console.log("CACHED", r, c, JSON.stringify(await w.cachedValue(idx, r, c)));
  console.log("ROWSF", JSON.stringify(await rows()));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
