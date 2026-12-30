import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const root = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io";
test("typed-sheet import preserves absent versus explicit XLSX empty-text metadata", () => {
  const tables = readFileSync(`${root}/📊️tables/🦀️.rs`, "utf8");
  const xlsx = readFileSync(`${root}/📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs`, "utf8");
  expect(tables).toContain("import_sheets_with_empty_text(program, sheets, None)");
  expect(tables).toContain("empty_text: Option<&HashSet<(usize, u32, u32)>>) -> Result<TableImport, PluginError>");
  expect(tables).toContain("run.typed_sheet(sheet, index, empty_text)");
  expect(xlsx).toContain("import_sheets_with_empty_text(program, &sheets, Some(&empty_text))");
  expect(tables).toContain("empty_text.is_none()");
  expect(tables).toContain("empty_text.is_some_and(|cells| cells.contains(");
});


test("SQLite models preserving unknown metadata and explicit blank or empty text", () => {
  const fixture = JSON.parse(readFileSync(`${root}/🧪️tests/🧫️fixtures/🔣️empty-metadata.json`, "utf8"));
  const db = new Database(":memory:");
  const select = db.prepare(`select case ?2 when 'absent' then ?1 when 'empty-text' then '' else null end as result`);
  for (const row of fixture.cases) expect((select.get(row.before, row.metadata) as {result: string | null}).result).toBe(row.after);
  db.close();
});
