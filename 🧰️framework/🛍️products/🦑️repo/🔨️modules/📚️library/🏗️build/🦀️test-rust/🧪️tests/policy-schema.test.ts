/** 🦀️ Checks the Rust test policy against both schema validators. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import policy from "../🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("the retained refusal text is required, bilingual, and closed", () => {
  const ajv = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/definitions/Policy" });
  const withoutText = structuredClone(policy) as any;
  delete withoutText.texts.retainedRefused;
  const withoutGerman = structuredClone(policy) as any;
  delete withoutGerman.texts.retainedRefused.de;
  const withUnknown = structuredClone(policy) as any;
  withUnknown.texts.unexpected = { en: "Unexpected", de: "Unerwartet" };
  for (const [value, valid] of [[policy, true], [withoutText, false], [withoutGerman, false], [withUnknown, false]] as const) {
    expect(validateJsonSchemaSubset(schema.definitions.Policy, value, schema).length === 0).toBe(valid);
    expect(ajv(value)).toBe(valid);
  }
});
