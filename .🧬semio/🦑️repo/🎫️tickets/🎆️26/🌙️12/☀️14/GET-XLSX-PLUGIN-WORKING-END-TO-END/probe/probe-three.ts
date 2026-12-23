/** 🔬️ Keyboard F2 edit, undo of an array and the fill of a selected cell, each read from the document. Usage: `bun probe-three.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";
import { matrix } from "../xlsx-window-model-harness.ts";

const out = join(import.meta.dir, "../🗑️generated/pane/probe-three");
const book = workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3], ["pear", 5], ["plum", 7]]) }]);
await inBrowser(async (j) => {
  await j.open(book, "Feature.xlsx", "Data", { A2: "apple" });
  const tool = j.page.locator('[id="tool.arrayFormula"]');
  if (!(await tool.isVisible())) await matrix.clickUncovered(j.page, '[id="framework.category.tool"]');
  await tool.click({ timeout: 15_000 });
  await j.select("Data", "D2:D4");
  const owner = j.page.locator('[data-slot="window"]').filter({ has: j.grid("Data") }).first();
  const line = owner.getByRole("textbox", { name: /^Array formula for D2:D4\b/u });
  await j.page.waitForTimeout(3_000);
  if (!(await line.isVisible())) await owner.locator('[id$=".search.toggle"]').first().click({ timeout: 10_000 });
  await line.fill("=B2:B4*2");
  await line.press("Enter");
  await j.page.waitForTimeout(6_000);
  console.log("[probe] array D2", await j.shown("Data", "D2"), "focus after create:", await j.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.getAttribute("aria-label")}`));
  await j.click("Data", "F6");
  await j.undo();
  await j.page.waitForTimeout(6_000);
  console.log("[probe] after undo with grid focus D2=", await j.shown("Data", "D2"), "D3=", await j.shown("Data", "D3"), "notices", JSON.stringify((await j.s.notices()).slice(-3)));
})("en", "probe-three", join(out, "array"));
