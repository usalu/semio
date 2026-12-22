import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { resolve } from "node:path";
import vectors from "./🧪️renderer-stage-vectors.json" with { type: "json" };
const root = process.cwd();
const stageRoot = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages");
const schema = (await import(resolve(stageRoot, "🧬️schema/🔣️.json"))).default;
const { validateJsonSchemaSubset } = await import(resolve(root, "🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const oracle = new Ajv2020({ strict: false });
test("the per-engine request agrees with independent Ajv", () => {
  const validate = oracle.compile(schema.definitions.Request);
  for (const row of vectors.requests) {
    expect(validate(row.request), row.id).toBe(row.valid);
    expect(validateJsonSchemaSubset(schema.definitions.Request, row.request).length === 0, row.id).toBe(row.valid);
  }
});
test("the per-engine result agrees with independent Ajv", () => {
  const validate = oracle.compile(schema.definitions.Result);
  for (const row of vectors.results) {
    expect(validate(row.result), row.id).toBe(row.valid);
    expect(validateJsonSchemaSubset(schema.definitions.Result, row.result).length === 0, row.id).toBe(row.valid);
  }
});
test("the per-engine producer owns the initial admission", () => {
  expect(schema.definitions.Protocol.const.grants["renderer-engine"]).toBe(3072);
});
