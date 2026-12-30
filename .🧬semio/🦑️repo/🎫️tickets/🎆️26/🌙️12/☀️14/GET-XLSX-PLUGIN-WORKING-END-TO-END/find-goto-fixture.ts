/** 📦 Writes the exact browser journey's neutral workbook under ticket-generated output. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { workbook, type Cell } from "./xlsx-user-workbook.ts";
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "find-goto-journey.json"), "utf8")) as { sheet: string; cells: Cell[] };
const out = join(import.meta.dir, "🗑️generated", "find-goto-journey");
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "fixture.xlsx"), workbook([{ name: fixture.sheet, cells: fixture.cells }]));
