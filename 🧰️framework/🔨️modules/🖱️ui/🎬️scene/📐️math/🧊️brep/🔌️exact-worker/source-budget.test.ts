import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️.json";
import { MAX_EXACT_SOURCE_BYTES, isExactPairedSource } from "./🟦️.ts";

test("the shared source byte limit agrees with the schema", () => {
  const validate = new Ajv().addSchema(schema, "exact").getSchema("exact#/$defs/sourceBytes")!;
  expect(MAX_EXACT_SOURCE_BYTES).toBe(schema.$defs.sourceBytes.maxItems);
  expect(validate(Array(MAX_EXACT_SOURCE_BYTES).fill(0))).toBe(true);
  expect(validate(Array(MAX_EXACT_SOURCE_BYTES + 1).fill(0))).toBe(false);
  expect(isExactPairedSource(new Uint8Array(MAX_EXACT_SOURCE_BYTES + 1))).toBe(false);
});
