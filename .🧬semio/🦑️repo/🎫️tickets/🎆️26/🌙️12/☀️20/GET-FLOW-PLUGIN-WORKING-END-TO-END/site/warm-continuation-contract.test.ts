import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./warm-continuation-contract.json" with { type: "json" };
import * as capacity from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";

test("proposed continuation witness has a real owner and obeys the independent contract", () => {
  const ajv = new Ajv();
  const valid = ajv.compile({ type: "object", required: ["version", "cases"], properties: { version: { const: 1 }, cases: { type: "array", minItems: 1, items: { type: "object", required: ["name", "live", "lane", "source", "toolchain", "units", "stages", "free", "demand", "admit"], properties: { name: { type: "string" }, live: { type: "boolean" }, lane: { type: "boolean" }, source: { type: "boolean" }, toolchain: { type: "boolean" }, units: { type: "boolean" }, stages: { type: "boolean" }, free: { type: "number" }, demand: { type: "number", minimum: 0 }, admit: { type: "boolean" } }, additionalProperties: false } } }, additionalProperties: false });
  expect(valid(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const expected = db.query("SELECT ?1 AND ?2 AND ?3 AND ?4 AND ?5 AND ?6 AND ?7 >= ?8").values(Number(row.live), Number(row.lane), Number(row.source), Number(row.toolchain), Number(row.units), Number(row.stages), row.free, row.demand)[0]![0];
      expect(Boolean(expected)).toBe(row.admit);
    }
  } finally { db.close(); }
  // The actual owner must issue and consume a one-use witness; the API does not yet exist.
  expect(typeof (capacity as Record<string, unknown>).issueCompilerContinuationWitnessV1).toBe("function");
});
