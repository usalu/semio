import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import fixture from "../🧫️fixtures/✏️rename/🔣️.json";

const schema = {
  type: "object",
  additionalProperties: false,
  required: ["action", "field", "cases"],
  properties: {
    action: { const: "patchLayer" },
    field: { const: "name" },
    cases: {
      type: "array",
      minItems: 2,
      items: { type: "object", additionalProperties: false, required: ["name", "locked", "renamable"], properties: { name: { type: "string", minLength: 1 }, locked: { type: "boolean" }, renamable: { type: "boolean" } } },
    },
  },
} as const;

test("✏️ the rename fixture is well-formed and only locked layers refuse renaming", () => {
  const validate = new Ajv2020({ strict: true }).compile(schema);
  expect(validate(fixture)).toBe(true);
  for (const entry of fixture.cases) expect(entry.renamable).toBe(!entry.locked);
});
