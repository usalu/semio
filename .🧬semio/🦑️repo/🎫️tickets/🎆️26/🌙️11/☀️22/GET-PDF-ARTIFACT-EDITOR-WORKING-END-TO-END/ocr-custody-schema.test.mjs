import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
const Ajv = createRequire(import.meta.url)("ajv");
const schema = JSON.parse(readFileSync(new URL("./ocr-custody.schema.json", import.meta.url), "utf8"));
const { base, cases } = JSON.parse(readFileSync(new URL("./ocr-custody-vectors.json", import.meta.url), "utf8"));
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.ok(validate(base), JSON.stringify(validate.errors));
for (const row of cases) {
  const claim = { ...base, ...row.patch, geometry: { ...base.geometry, ...row.geometryPatch } };
  const expectedShape = !["noncanonical u64", "zero user unit"].includes(row.name);
  assert.equal(validate(claim), expectedShape, row.name);
}
const roundtrip = JSON.parse(JSON.stringify(base));
assert.equal(roundtrip.operation, "4611686018427387924");
assert.equal(roundtrip.generation, "4611686018427387925");
assert.notEqual(roundtrip.operation, roundtrip.generation);
console.log(cases.length + " AJV shape vectors passed; semantic validation is separate");
