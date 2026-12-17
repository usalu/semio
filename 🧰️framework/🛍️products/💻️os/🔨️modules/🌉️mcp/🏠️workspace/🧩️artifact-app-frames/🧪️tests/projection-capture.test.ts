import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./projection-capture.schema.json" with { type: "json" };
import fixture from "./projection-capture.json" with { type: "json" };

test("projection captures follow the shared schema and exact session frontier", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  for (const row of fixture.cases) expect(validate(row.capture)).toBe(row.valid);
  const identity = (name: string) => {
    const capture = fixture.cases.find((row) => row.name === name)!.capture;
    return JSON.stringify([capture["owner-session"], capture.receipt]);
  };
  for (const row of fixture.comparisons) expect(identity(row.left) === identity(row.right)).toBe(row.same);
});
