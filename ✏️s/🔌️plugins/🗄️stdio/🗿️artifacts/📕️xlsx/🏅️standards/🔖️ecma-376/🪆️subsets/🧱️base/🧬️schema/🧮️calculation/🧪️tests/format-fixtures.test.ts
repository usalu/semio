import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import textSchema from "./text-format.schema.json";
import textCases from "./text-format-cases.json";
import fixedSchema from "./fixed.schema.json";
import fixedCases from "./fixed-cases.json";
import charSchema from "./windows-1252.schema.json";
import charCases from "./windows-1252.json";
import valueSchema from "./value-to-text.schema.json";
import valueCases from "./value-to-text.json";

test("format fixtures match their neutral schemas", () => {
  const ajv = new Ajv2020();
  expect(ajv.validate(textSchema, textCases)).toBe(true);
  expect(ajv.validate(fixedSchema, fixedCases)).toBe(true);
  expect(ajv.validate(charSchema, charCases)).toBe(true);
  expect(ajv.validate(valueSchema, valueCases)).toBe(true);
});
