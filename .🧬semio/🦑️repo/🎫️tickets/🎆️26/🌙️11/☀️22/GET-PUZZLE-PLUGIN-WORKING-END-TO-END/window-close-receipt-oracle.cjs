const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const Ajv = require("ajv");
const Decimal = require("decimal.js");

const fixture = JSON.parse(readFileSync(`${__dirname}/window-close-receipt-cases.json`, "utf8"));
const vector = { type: "array", minItems: 4, maxItems: 4, items: { type: "integer", minimum: 0 } };
const validate = new Ajv().compile({
  type: "object", required: ["schema", "cases"], additionalProperties: false,
  properties: {
    schema: { const: "test.window.genesis.close-receipt.v1" },
    cases: { type: "array", minItems: 3, items: {
      type: "object", required: ["name", "before", "after", "reported", "expectedDelta", "conformant"], additionalProperties: false,
      properties: { name: { type: "string", minLength: 1 }, before: vector, after: vector, reported: vector, expectedDelta: vector, conformant: { type: "boolean" } },
    } },
  },
});
assert(validate(fixture), JSON.stringify(validate.errors));
for (const test of fixture.cases) {
  const delta = test.after.map((value, index) => new Decimal(value).minus(test.before[index]));
  assert(delta.every(value => !value.isNegative()), test.name);
  assert.deepEqual(delta.map(value => value.toNumber()), test.expectedDelta, test.name);
  assert.equal(delta.every((value, index) => value.eq(test.reported[index])), test.conformant, test.name);
}
console.log(`${fixture.cases.length} receipt cases validated with Ajv and Decimal`);
