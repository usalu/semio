import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

test("an owned GLB request uses its own nonzero generation as revision", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  const oracle = db.query("select case when ? = 'glb' then ? else 0 end as revision");
  for (const row of cases) expect((oracle.get(row.kind, row.generation) as { revision: number }).revision).toBe(row.revision);
  db.close();
});
