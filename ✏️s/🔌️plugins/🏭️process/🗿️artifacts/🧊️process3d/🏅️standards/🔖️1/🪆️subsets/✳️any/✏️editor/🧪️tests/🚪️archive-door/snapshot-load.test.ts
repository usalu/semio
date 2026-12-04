import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("snapshot load vector has the independent plate expectations", () => {
  const read = (name: string) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
  const vector = read("snapshot-load.json");
  expect(new Ajv({ strict: true }).compile(read("snapshot-load.schema.json"))(vector)).toBe(true);
  expect(vector).toEqual({ stockId: "plate", stockLabel: "Plate", stepIds: ["drill-1", "drill-2", "drill-3", "drill-4"] });
});

test("Editor cancellation vectors distinguish stale and current generations", () => {
  const cases = JSON.parse(readFileSync(new URL("cancel-operation.json", import.meta.url), "utf8"));
  const schema = { type: "array", minItems: 2, maxItems: 2, items: { type: "object", additionalProperties: false, required: ["generationOffset", "refused"], properties: { generationOffset: { type: "integer", minimum: 0 }, refused: { type: "boolean" } } } };
  expect(new Ajv({ strict: true }).compile(schema)(cases)).toBe(true);
  expect(cases).toEqual([{ generationOffset: 1, refused: true }, { generationOffset: 0, refused: false }]);
});
