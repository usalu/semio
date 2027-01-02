import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./natural-source-effect-admission.schema.json" with { type: "json" };
import cases from "./natural-source-effect-admission.fixture.json" with { type: "json" };
test("original Source governs decoder effect admission", () => {
  expect(new Ajv2020().compile(schema)(cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const oracle = db.query("select case when ?1 != ?2 then \"refuse\" when ?3 = 0 then \"yield\" when ?4 = 1 then \"cancel\" else \"execute\" end as outcome");
    for (const row of cases) expect(oracle.get(row.bound, row.current, Number(row.funded), Number(row.cancelled))).toEqual({ outcome: row.expected });
  } finally { db.close(); }
});
