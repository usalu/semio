/** 📦 Writes the exact neutral freeze journey workbook to the ticket-generated folder. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { workbook } from "./xlsx-user-workbook.ts";
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "freeze-menu-journey.json"), "utf8")) as { sheet: string; rowCount: number; header: string; rowPrefix: string };
const cells = Array.from({ length: fixture.rowCount }, (_, index) => ({ ref: `A${index + 1}`, value: index === 0 ? fixture.header : `${fixture.rowPrefix}${index + 1}` }));
const out = join(import.meta.dir, "🗑️generated", "freeze-menu-journey"); mkdirSync(out, { recursive: true });
writeFileSync(join(out, "input.xlsx"), workbook([{ name: fixture.sheet, cells }]));
