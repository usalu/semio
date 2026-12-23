/** 🔬️ Time from Enter to the shown result of a formula entry (five entries, median) at 1,000 and 30,000 cells, with the Source tab hidden behind Details; with
 * `source` also: the Source tab shows content, and an edit is in it afterwards. Usage: `bun probe-formula.ts label [source]` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const [label, check] = process.argv.slice(2);
for (const rows of [100, 3000]) {
  await inBrowser(async (j) => {
    await j.open(workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]), "Formula.xlsx", "Data", { A1: "0" });
    await j.page.waitForTimeout(5_000);
    const times: number[] = [];
    for (let entry = 1; entry <= 5; entry += 1) {
      const reference = `C${entry}`;
      await j.select("Data", reference);
      await j.editor("Data", reference);
      await j.page.keyboard.type(`=A1+${entry}000`);
      const started = performance.now();
      await j.page.keyboard.press("Enter");
      await j.expectCells("Data", { [reference]: `${entry}000` }, "formula", 60_000);
      times.push(Math.round(performance.now() - started));
      await j.page.waitForTimeout(1_500);
    }
    console.log(`[probe] ${label} ${rows * 10} formula entry, Source tab hidden: median ${[...times].sort((a, b) => a - b)[2]} ms of ${times.join(" ")}`);
    if (check !== "source" || rows !== 100) return;
    const tab = (name: string) => j.page.locator(`[id^="mode-dock-tab-"][id*="${name}"]`).first();
    const content = () => tab("snapshot-source").evaluate((element) => (element.closest('[data-slot="mode-dock-stack"]') as HTMLElement).innerText);
    await tab("snapshot-source").click({ timeout: 15_000 });
    await j.page.waitForTimeout(5_000);
    const before = await content();
    console.log(`[probe] ${label} Source tab: ${before.length} characters: ${JSON.stringify(before.slice(0, 200))}; holds 7654321: ${before.includes("7654321")}`);
    await j.shot("source-before");
    await tab("snapshot-details").click({ timeout: 15_000 });
    await j.type("Data", "A1", "7654321");
    await j.page.waitForTimeout(3_000);
    await tab("snapshot-source").click({ timeout: 15_000 });
    await j.page.waitForTimeout(5_000);
    const after = await content();
    console.log(`[probe] ${label} Source tab after the edit: ${after.length} characters; holds 7654321: ${after.includes("7654321")}; changed ${after !== before}`);
    await j.shot("source-after");
    await tab("snapshot-details").click({ timeout: 15_000 });
    await j.type("Data", "A1", "8765432");
    await j.page.waitForTimeout(3_000);
    await tab("snapshot-source").click({ timeout: 15_000 });
    await j.page.waitForTimeout(5_000);
    const again = await content();
    console.log(`[probe] ${label} Source tab shown a second time after another edit: ${again.length} characters; holds 8765432: ${again.includes("8765432")}, still the old 7654321: ${again.includes("7654321")}`);
    await j.shot("source-again");
  })("en", `formula-${label}-${rows * 10}`, join(import.meta.dir, `../🗑️generated/pane/formula-${label}-${rows * 10}`)).catch((error) => console.log(`[probe] ${label} ${rows * 10} stopped: ${String(error).slice(0, 300)}`));
}
