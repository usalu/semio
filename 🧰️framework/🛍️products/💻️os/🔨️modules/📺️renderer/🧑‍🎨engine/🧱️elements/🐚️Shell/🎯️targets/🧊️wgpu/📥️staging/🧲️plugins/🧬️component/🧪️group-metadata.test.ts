import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./🧪️group-metadata.json";

test("the portable group metadata cases have a closed shape and independent precedence", () => {
  const row = {
    type: "object",
    additionalProperties: false,
    required: ["id", "tags", "dependencies"],
    properties: {
      id: { type: "string", minLength: 1 },
      tags: { type: "array", items: { type: "string" } },
      dependencies: { type: "array", items: { type: "string" } },
    },
  };
  const rows = { type: "array", items: row };
  const schema = {
    type: "array",
    minItems: 1,
    items: {
      type: "object",
      additionalProperties: false,
      required: ["name", "catalog", "retained", "resident", "expected"],
      properties: { name: { type: "string" }, catalog: rows, retained: rows, resident: rows, expected: rows },
    },
  };
  expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
  for (const entry of cases) {
    const actual = new Map([...entry.catalog, ...entry.retained, ...entry.resident].map(value => [value.id, value]));
    expect([...actual.values()].sort((left, right) => left.id.localeCompare(right.id))).toEqual(entry.expected);
  }
});
