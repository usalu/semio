/** 🔬️ Does the pane boot and open a workbook? Exit 0 only when a cell of an opened file is drawn. Usage: `bun probe-boot.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

process.exitCode = 1;
await inBrowser(async (j) => {
  await j.open(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3]]) }]), "Boot.xlsx", "Data", { A2: "apple" });
  console.log(`[probe] boots and opens; notices ${JSON.stringify((await j.s.notices()).slice(-2))}`);
  process.exitCode = 0;
})("en", "boot", join(import.meta.dir, "../🗑️generated/pane/boot")).catch((error) => console.log(`[probe] does not boot: ${String(error).slice(0, 400)}`));
