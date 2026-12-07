/** 🧪️ Independent neutral witness for the two-page Cut selection. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./🧪️paged-cut.json";

test("the selected IDs require two canonical mutation pages", () => {
  const valid = new Ajv().compile({ type: "object", required: ["ids", "itemsPerPage", "expectedPageCount"], properties: { ids: { type: "array", minItems: 1, uniqueItems: true, items: { type: "string", minLength: 1 } }, itemsPerPage: { const: 64 }, expectedPageCount: { const: 2 } }, additionalProperties: false });
  expect(valid(fixture)).toBe(true);
  expect(Math.ceil(fixture.ids.length / fixture.itemsPerPage)).toBe(fixture.expectedPageCount);
});
