import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import rows from "./loan-attribution.json" with { type: "json" };

test("loan attribution distinguishes both sources of the same shortage", () => {
  const schema = { type: "array", items: { type: "object", additionalProperties: false, required: ["semantic", "infrastructure", "physical", "expected", "limit"], properties: { semantic: { type: "integer", minimum: 0 }, infrastructure: { type: "integer", minimum: 0 }, physical: { type: "integer", minimum: 0 }, expected: { type: "integer", minimum: 0 }, limit: { enum: ["semantic", "physical", "both"] } } } };
  expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
  const db = new Database(":memory:");
  const query = db.query("WITH v AS (SELECT ? AS s, ? AS i, ? AS p) SELECT min(s, p, s + i) AS amount, CASE WHEN s = p THEN 'both' WHEN s < p THEN 'semantic' ELSE 'physical' END AS limiter FROM v");
  for (const row of rows) {
    const result = query.get(row.semantic, row.infrastructure, row.physical) as { amount: number; limiter: string };
    expect(result).toEqual({ amount: row.expected, limiter: row.limit });
  }
  db.close();
});
