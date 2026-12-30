import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧫️folder-capture-wire.schema.json";
import cases from "./🧫️folder-capture-wire.json";
test("worker custody message shapes reject fabricated permits and outcomes", () => {
  const valid = new Ajv().compile(schema);
  for (const row of cases) expect(valid(row.message)).toBe(row.valid);
});
