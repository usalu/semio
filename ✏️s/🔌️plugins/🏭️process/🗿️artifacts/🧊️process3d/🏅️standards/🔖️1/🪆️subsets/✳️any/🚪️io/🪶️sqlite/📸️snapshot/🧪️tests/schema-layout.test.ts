import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import sql from "../🗄️.sql" with { type: "text" };
import { processSqliteLayout } from "../schema-layout";

test("Process SQLite layout follows the canonical SQL schema", () => {
  const db = new Database(":memory:");
  try {
    db.run(sql);
    const tables = db.query("SELECT name FROM sqlite_master WHERE type='table' ORDER BY rowid").all() as { name: string }[];
    const layout = processSqliteLayout(sql);
    expect(layout.map(table => table.name)).toEqual(tables.map(table => table.name));
    expect(layout.length).toBe(123);
    for (const table of layout) {
      const columns = db.query(`PRAGMA table_info("${table.name}")`).all() as { name: string; type: string }[];
      expect(table.width).toBe(columns.length);
      expect(table.floats.map(column => column.index)).toEqual(columns.flatMap((column, index) => column.type === "REAL" ? [index] : []));
      for (const column of table.floats) {
        expect(columns.some(value => value.name === columns[column.index]!.name + "_ieee754_bits")).toBe(true);
        expect(columns.some(value => value.name === columns[column.index]!.name + "_numeric_class")).toBe(true);
      }
    }
  } finally { db.close(); }
});
