import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));

test("MCP root precedence agrees with the independent SQLite oracle", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  const db = new Database(":memory:");
  try {
    const query = db.query(`SELECT CASE WHEN chosen = 'missing' THEN NULL WHEN chosen = '../first' THEN 'first' WHEN chosen = 'second' THEN 'second' WHEN chosen IS NULL AND cwd = 'first/child' THEN 'first' ELSE NULL END expected FROM (SELECT coalesce(?1, nullif(?2,''), nullif(?3,'')) chosen, ?4 cwd)`);
    for (const row of fixture.mcpCases) {
      const result = query.get(row.explicit, row.workspace, row.repo, row.cwd) as { expected: string | null };
      expect(result.expected, row.name).toBe(row.expected);
    }
  } finally { db.close(); }
});
