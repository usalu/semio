import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./name-stage-context-cases.json" with { type: "json" };
import schema from "./name-stage-context.schema.json" with { type: "json" };

test("selected Name context vectors agree with an independent window and selection oracle", () => {
  const validate = new Ajv().compile(schema);
  expect(validate(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const oracle = db.query<{ accepted: number }, [string, string, string]>("SELECT ?1 = 's.stdio.ifc4.inspector' AND json_extract(?2, '$[0]') = 'ifc-16' AND ?3 = 'ifc-inspector-1' AS accepted");
    for (const row of fixture.cases) expect(oracle.get(row.kind, JSON.stringify(row.selection), "tokenWindow" in row ? row.tokenWindow : "ifc-inspector-1")?.accepted === 1, row.id).toBe(row.accepted);
  } finally { db.close(); }
});
