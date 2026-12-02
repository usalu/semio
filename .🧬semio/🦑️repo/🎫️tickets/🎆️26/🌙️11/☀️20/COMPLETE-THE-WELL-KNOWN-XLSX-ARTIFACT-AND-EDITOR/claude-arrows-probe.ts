import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
const out = join(import.meta.dir, "🗑️generated/arrows-probe");
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", out);
const page = s.page;
const sel = () => page.evaluate(() => [...document.querySelectorAll('[role="grid"][aria-label="Calc"] [aria-selected="true"]')].map(e => (e.getAttribute("data-table-cell-id") ?? "").replace("Calc!", "")).sort().join(","));
const act = () => page.evaluate(() => { const a = document.activeElement as HTMLInputElement | null; return a ? `${a.tagName}:${a.getAttribute("aria-label") ?? a.getAttribute("data-table-cell-id") ?? ""}:${a.selectionStart}/${a.value?.length}` : "none"; });
try {
  await s.boot();
  await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await page.waitForTimeout(8000);
  const cell = (r: string) => page.locator(`[role="grid"][aria-label="Calc"] [data-table-cell-id="Calc!${r}"]`).first();
  for (let i = 0; i < 6; i++) {
    await cell("A1").click(); await page.waitForTimeout(600);
    const log = [`click sel=${await sel()} act=${await act()}`];
    for (const k of ["Shift+ArrowDown", "Shift+ArrowDown", "Shift+ArrowRight"]) { await page.keyboard.press(k); log.push(`${k} act=${await act()}`); }
    await page.waitForTimeout(1500);
    console.log(i, log.join(" | "), "FINAL", await sel());
  }
} catch (e) { console.log("fatal", String(e).slice(0, 300)); } finally { await s.browser.close(); }
