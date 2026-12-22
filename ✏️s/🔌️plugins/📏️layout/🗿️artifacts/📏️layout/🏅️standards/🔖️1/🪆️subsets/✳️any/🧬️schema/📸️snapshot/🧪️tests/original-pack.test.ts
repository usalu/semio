import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./original-pack.json";

test("the original Pack data field fixture has the expected named value", () => {
  const validate = new Ajv().compile({ type: "object", additionalProperties: false, required: ["questionId", "value"], properties: { questionId: { const: "project-name" }, value: { const: "Example" } } });
  expect(validate(fixture)).toBe(true);
  expect(Object.fromEntries([[fixture.questionId, fixture.value]])).toEqual({ "project-name": "Example" });
});
