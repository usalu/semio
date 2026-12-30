/** 📦 Writes the two neutral browser inputs to the ticket-generated folder. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { workbook, type Cell } from "./xlsx-user-workbook.ts";
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "file-menu-journey.json"), "utf8")) as Record<"first" | "second", { sheet: string; cells: Cell[] }> & { edited: string };
const out = join(import.meta.dir, "🗑️generated", "file-menu-journey"); mkdirSync(out, { recursive: true });
for (const kind of ["first", "second"] as const) writeFileSync(join(out, `${kind}.xlsx`), workbook([{ name: fixture[kind].sheet, cells: fixture[kind].cells }]));
const edited = fixture.first.cells.map(cell => cell.ref === "A1" ? { ...cell, value: fixture.edited } : cell);
writeFileSync(join(out, "simulated-export.xlsx"), workbook([{ name: fixture.first.sheet, cells: edited }]));
writeFileSync(join(out, "simulated-export.expect.json"), JSON.stringify({ sheetNames: [fixture.first.sheet], cells: { [`${fixture.first.sheet}!A1`]: fixture.edited, [`${fixture.first.sheet}!B1`]: "keep" }, exactSheets: [fixture.first.sheet] }));
