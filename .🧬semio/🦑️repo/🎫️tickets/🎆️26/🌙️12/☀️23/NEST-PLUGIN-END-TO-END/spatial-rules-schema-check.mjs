import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const { default: Ajv } = createRequire(resolve("package.json"))("ajv");
const ajv = new Ajv({ strict: false, validateFormats: false, allErrors: true });
const folder = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const read = (file) => JSON.parse(readFileSync(join(folder, file), "utf8"));
const mutation = ajv.compile(read("🧬️schema/🧬️mutations/📐️change-rules/🧬️schema/🔣️.json"));
const aggregate = ajv.compile(read("🧬️schema/🧬️mutations/🔣️.json"));
const schema = read("🧬️schema/🔺️diff/🔣️.json");
const patch = ajv.compile({ $ref: "#/definitions/Rules3dPatch", definitions: schema.definitions });
const valid = (validate, doc) => assert.equal(validate(doc), true, JSON.stringify(validate.errors));
const fixture = read("🧪️tests/🧫️fixtures/rule-field-concurrency.json");
const cases = {
  ...fixture,
  clearance: { expected: 0, replacement: 4 },
  minSupportRatio: { expected: 0.8, replacement: 0.6 },
  gravity: { expected: true, replacement: false },
  lifoUnload: { expected: false, replacement: true },
  noInterlocking: { expected: false, replacement: true },
  cavityNesting: { expected: false, replacement: true },
  targetVolume: { expected: null, replacement: 500.0 },
  searchLanes: { expected: null, replacement: 3 },
  stallRounds: { expected: 5, replacement: null },
};
for (const [kind, field] of Object.entries(cases)) {
  const edit = { kind, ...field };
  valid(mutation, { edit });
  valid(aggregate, { mutation: "changeRules", edit });
  valid(patch, { edits: [edit] });
  assert.equal(mutation({ edit: { ...edit, expected: undefined } }), false);
  assert.equal(mutation({ edit: { ...edit, quantity: 3 } }), false);
}
valid(patch, { edits: [{ kind: "balanceX", ...fixture.balanceX }, { kind: "balanceY", ...fixture.balanceY }] });
assert.equal(patch({ edits: [] }), false);
assert.equal(aggregate({ mutation: "changeRules", rules: { seed: 8 } }), false);
assert.equal(mutation({ edit: { kind: "searchLanes", expected: null, replacement: 17 } }), false);
console.log("Passed Ajv checks for all 15 guarded spatial rule kinds and ordered patch records.");
