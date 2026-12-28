/** 🧪️ The limits against the shared admission table, with `ajv` (the JSON schema) as independent oracle. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { BLOB_LIMITS_DEFAULT, BLOB_LIMIT_TEXTS, blobLimitRefusal, type BlobCharge } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

test("the fixture's limits match the schema", () => {
  expect(new Ajv({ strict: false }).addSchema(schema).validate(`${schema.$id}#/$defs/BlobLimitsV1`, fixture.limits)).toBe(true);
});

test("the default limits are the schema's and the fixture's", () => {
  const properties = schema.$defs.BlobLimitsV1.properties;
  expect(BLOB_LIMITS_DEFAULT).toEqual(fixture.limits);
  expect(Object.fromEntries(Object.entries(properties).map(([name, property]) => [name, property.default]))).toEqual(fixture.limits);
});

for (const row of fixture.admissions)
  test(`admission: ${row.name}`, () => {
    expect(blobLimitRefusal(fixture.limits, row.held as BlobCharge[], row.unconfirmed, row.added as BlobCharge[])).toBe(row.refusal as never);
  });

test("every refusal has English and German words", () => {
  expect(Object.keys(BLOB_LIMIT_TEXTS)).toEqual(schema.$defs.BlobLimitCodeV1.enum);
  for (const text of Object.values(BLOB_LIMIT_TEXTS)) expect([text.en.length > 0, text.de.length > 0]).toEqual([true, true]);
});
