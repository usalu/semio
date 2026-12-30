import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./cases.schema.json";
import cases from "./cases.json";

test("coverage corpus conforms to its neutral schema", () => {
  const valid = new Ajv2020().compile(schema);
  expect(valid(cases)).toBe(true);
  expect(valid({ cases: [{ ...cases.cases[0], payload: [256] }] })).toBe(false);
  expect(valid({ cases: [{ ...cases.cases[0], expected: "durable" }] })).toBe(false);
});
