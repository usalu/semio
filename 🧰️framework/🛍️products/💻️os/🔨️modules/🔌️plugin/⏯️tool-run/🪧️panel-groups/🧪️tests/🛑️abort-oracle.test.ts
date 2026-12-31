import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import rows from "./🧫️fixtures/🛑️abort.json";
import schema from "./🧫️fixtures/🛑️abort.schema.json";

test("abort display cases agree with the publication boundary", () => {
  expect(new Ajv().validate(schema, rows)).toBe(true);
  const db = new Database(":memory:");
  try {
    const query = db.query("SELECT ? <> 'finalizing' OR (? = 0 AND (? IS NULL OR ? IN ('preparing', 'preparingCursor', 'preflightingCommit'))) AS enabled");
    for (const row of rows) {
      const actual = query.get(row.state, Number(row.published), row.phase, row.phase) as { enabled: number };
      expect(Boolean(actual.enabled)).toBe(row.enabled);
    }
  } finally { db.close(); }
});
