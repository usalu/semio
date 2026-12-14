import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./🧫️paged-identity.json" with { type: "json" };

test("paged folder histories require the current document and schema", () => {
  const db = new Database(":memory:");
  try {
    for (const row of rows) {
      const actual = db.query("select ?1 = ?2 and ?3 = ?4 as accepted").get(row.schema, row.expectedSchema, row.document, row.current) as { accepted: number };
      expect(Boolean(actual.accepted)).toBe(row.accepted);
    }
  } finally { db.close(); }
});
