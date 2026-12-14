import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "../🧬️schema/absence-cases.schema.json";
import fixture from "./absence-cases.json";
import viewSchema from "../🧬️schema/materialized-view-cases.schema.json";
import viewCases from "./materialized-view-cases.json";

test("formula absence cases conform to the closed neutral schema", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(new Set(fixture.cases.map((value) => value.id)).size).toBe(fixture.cases.length);
  expect(new Set(fixture.retirementCases.map((value) => value.id)).size).toBe(fixture.retirementCases.length);
});

test("selected-cell view cases conform to the closed neutral schema", () => {
  const validate = new Ajv2020({ strict: false }).compile(viewSchema);
  expect(validate(viewCases), JSON.stringify(validate.errors)).toBe(true);
  expect(new Set(viewCases.map((value) => value.id)).size).toBe(viewCases.length);
});
