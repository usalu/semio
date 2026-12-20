/** 🧪️ Independent JSON Schema check for preserved source typography. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";

const read = (file: string) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const fixture = read("🧫️fixtures/🔣️.json"), schema = read("🧫️fixtures/🧬️.json");
const validate = new Ajv2020({ strict: false }).compile({ ...schema, $ref: "#/$defs/sourceText" });
const metadataSchema = read("../🧬️schema/🔣️.json");
const validateMetadata = new Ajv2020({ strict: false }).compile(metadataSchema);

test("source names and size expressions retain XML-safe text", () => {
  expect(metadataSchema.$defs.sourceText).toEqual(schema.$defs.sourceText);
  for (const value of [...fixture.families, ...fixture.expressions]) expect(validate(value)).toBe(true);
  for (const value of fixture.invalid) expect(validate(value)).toBe(false);
  for (const value of fixture.unitless) expect(Number.isFinite(value) && value >= 0).toBe(true);
  expect(Buffer.byteLength("é".repeat(fixture.temporaryMaximumUtf8Bytes / 2 + 1), "utf8")).toBeGreaterThan(fixture.temporaryMaximumUtf8Bytes);
  expect(validateMetadata({})).toBe(true);
  expect(validateMetadata({ family: fixture.families[0], size: fixture.expressions[0], transform: [1, 0, 0, 1, 4, 5] })).toBe(true);
  expect(validateMetadata({ family: "", size: -1 })).toBe(false);
});
