/** 🔬️ Time from asking for a panel to its content, ten times each: the column filter's values, the value field of a conditional format and the title field of a
 * chart. A panel that has not shown after 60 s counts as stalled and ends its series. Usage: `bun probe-panels-time.ts en|de` */
import { join } from "node:path";
import { inBrowser, type Seat } from "../xlsx-user-grid.ts";
import { rowCells, workbook, type Locale } from "../xlsx-user-workbook.ts";

const locale = process.argv[2] as Locale;
const book = () => workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3], ["pear", 5], ["plum", 7]]) }]);
const series = (name: string, prepare: (j: Seat) => Promise<void>, open: (j: Seat) => Promise<void>, content: (j: Seat) => ReturnType<Seat["node"]>, close: (j: Seat) => Promise<void>) =>
  inBrowser(async (j) => {
    await j.open(book(), "Panels.xlsx", "Data", { A2: "apple" });
    await prepare(j);
    const times: number[] = [];
    for (let round = 1; round <= 10; round += 1) {
      const started = performance.now();
      await open(j);
      const shown = await content(j).first().waitFor({ timeout: 60_000 }).then(() => true, () => false);
      if (!shown) {
        await j.shot(`${name}-stalled`);
        console.log(`[probe] ${locale} ${name} FAIL round ${round}: no content within 60 s; earlier ${times.join(" ")} ms`);
        return;
      }
      times.push(Math.round(performance.now() - started));
      await close(j);
      await j.page.waitForTimeout(2_000);
    }
    const sorted = [...times].sort((a, b) => a - b);
    console.log(`[probe] ${locale} ${name}: median ${sorted[5]} ms, max ${sorted[9]} ms of ${times.join(" ")}`);
  })(locale, `panels-${name}-${locale}`, join(import.meta.dir, `../🗑️generated/pane/panels-${name}-${locale}`)).catch((error) => console.log(`[probe] ${locale} ${name} FAIL stopped: ${String(error).slice(0, 300)}`));

await series(
  "filter",
  async (j) => {
    await j.select("Data", "A1");
    await j.press("filter");
    await j.page.waitForTimeout(5_000);
  },
  (j) => j.cell("Data", "A1").locator("[data-table-filter]").click({ timeout: 30_000 }),
  (j) => j.page.locator('[data-ui-node-key^="xlsx-data-value-"]'),
  (j) => j.page.keyboard.press("Escape"),
);
await series(
  "rules-value",
  async (j) => j.select("Data", "B2:B4"),
  (j) => j.command("rules-conditional"),
  (j) => j.node("xlsx-rules-value1"),
  (j) => j.node("xlsx-rules-close").click({ timeout: 15_000 }),
);
await series(
  "chart-title",
  async (j) => j.select("Data", "A1:B4"),
  (j) => j.command("insert-chart"),
  (j) => j.node("xlsx-drawing-title"),
  async (j) => {
    await j.press("undo");
    await j.page.waitForTimeout(2_000);
    await j.select("Data", "A1:B4");
  },
);
