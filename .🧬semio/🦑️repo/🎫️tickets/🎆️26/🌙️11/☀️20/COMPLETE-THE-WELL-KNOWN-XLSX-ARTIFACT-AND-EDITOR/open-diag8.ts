import {session} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const s = await session("en", "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/open/diag"));
const press = async (chord: string) => { await s.page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await s.page.keyboard.press(chord); };
s.page.on("console", m => { const t = m.text(); if (!/typed-operation|vite|DevTools/.test(t)) console.log("C " + m.type() + " " + t.slice(0, 400)); });
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  const w = workbook(s);
  await s.page.waitForTimeout(3000);
  await w.setCell("Calc", "A1", "4");
  console.log("A1", await w.value("Calc", "A1"));
  await press("Meta+z"); await s.page.waitForTimeout(3000);
  console.log("after undo", await w.value("Calc", "A1"), JSON.stringify((await s.notices()).slice(-2)));
  await press("Meta+Shift+z"); await s.page.waitForTimeout(4000);
  console.log("after redo shift+z", await w.value("Calc", "A1"));
  await press("Meta+y"); await s.page.waitForTimeout(4000);
  console.log("after redo y", await w.value("Calc", "A1"));
  const hist = await s.page.evaluate(() => (document.querySelector("[data-history-json]") as HTMLElement | null)?.getAttribute("data-history-json")?.slice(0, 600));
  console.log("HIST", hist);
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
