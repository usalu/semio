import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const [schemaPath, modulePath] = process.argv.slice(2);
const schema = JSON.parse(readFileSync(schemaPath, "utf8"));
const cases = JSON.parse(readFileSync(new URL("./overlay-schema-cases.json", import.meta.url), "utf8"));
const validate = new Ajv2020().compile(schema);
const [valid] = cases.valid;
const invalid = cases.invalidOverrides.map(overrides => ({ ...valid, ...overrides }));
for (const key of cases.missing) {
  const incomplete = { ...valid };
  delete incomplete[key];
  invalid.push(incomplete);
}
for (const [expected, records] of [[true, cases.valid], [false, invalid]]) {
  for (const record of records) {
    assert.equal(validate(record), expected);
    assert.equal(validateJsonSchemaSubset(schema, record).length === 0, expected);
  }
}
await import(new URL(modulePath, `file://${process.cwd()}/`));
console.log(`Preparation overlay module loaded and both validators agreed on ${cases.valid.length + invalid.length} cases.`);
