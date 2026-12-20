import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./🔣️archive-arming.json";

test("linked archive arming gate follows SQLite boolean semantics", () => {
  const db = new Database(":memory:");
  const query = db.query("SELECT ?1 AND NOT ?2 AND NOT ?3 AND NOT ?4 AS blocked");
  for (const row of rows) {
    const result = query.get(Number(row.linked), Number(row.armed), Number(row.cancelled), Number(row.closing)) as { blocked: number };
    expect(Boolean(result.blocked)).toBe(row.blocked);
  }
  db.close();
});
