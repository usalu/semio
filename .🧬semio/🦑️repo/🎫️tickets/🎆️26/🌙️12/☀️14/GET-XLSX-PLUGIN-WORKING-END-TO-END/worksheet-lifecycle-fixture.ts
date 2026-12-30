/** 📚 Writes neutral worksheet lifecycle fixtures for independent inspection. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { workbook } from "./xlsx-user-workbook.ts";
const f = JSON.parse(readFileSync(join(import.meta.dir, "worksheet-lifecycle-journey.json"), "utf8"));
const out = join(import.meta.dir, "🗑️generated", "worksheet-lifecycle-journey"); mkdirSync(out, { recursive: true });
writeFileSync(join(out, "input.xlsx"), workbook(f.initial));
writeFileSync(join(out, "removed-model.xlsx"), workbook([{name: f.rename, cells: []}, f.initial[0]]));
writeFileSync(join(out, "restored-model.xlsx"), workbook([{name: f.rename, cells: []}, ...f.initial]));
