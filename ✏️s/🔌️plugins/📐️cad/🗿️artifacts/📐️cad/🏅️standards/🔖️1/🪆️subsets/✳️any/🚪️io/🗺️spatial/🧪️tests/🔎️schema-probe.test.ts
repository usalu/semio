import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🧫️fixtures/🔎️schema-probe.json";

test("SQLite identifies only an exact top-level modelspace schema", () => {
  const db = new Database(":memory:");
  try {
    const query = db.query("SELECT coalesce(json_extract(?1, '$.schema') = 'spatial.modelspace', 0) AS modelspace");
    for (const row of fixture.cases) expect(query.get(row.json)).toEqual({ modelspace: Number(row.modelspace) });
  } finally { db.close(); }
});
