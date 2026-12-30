import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const require = createRequire(resolve("package.json"));
const { default: Ajv } = require("ajv");
const ajv = new Ajv({ strict: false, validateFormats: false, allErrors: true });
const root = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts";
const sub = (dimension) => join(root, dimension, "🏅️standards/🔖️1/🪆️subsets/✳️any");
const read = (...parts) => JSON.parse(readFileSync(join(...parts), "utf8"));
const assertValid = (validate, value) => assert.equal(validate(value), true, JSON.stringify(validate.errors));

const two = sub("◻️2d");
const twoMutations = join(two, "🧬️schema/🧬️mutations");
const fields = read(twoMutations, "🧪️tests/🧫️fixtures/part-field-guard.json");
const partFolder = readdirSync(twoMutations).find((name) => name.endsWith("change-part"));
const validPart = ajv.compile(read(twoMutations, partFolder, "🧬️schema/🔣️.json"));
const validTwoMutation = ajv.compile(read(twoMutations, "🔣️.json"));
for (const edit of [
  { kind: "priority", expected: fields.priority, replacement: fields.nextPriority },
  { kind: "spacing", expected: fields.spacing, replacement: fields.nextSpacing },
  { kind: "label", expected: fields.label, replacement: null },
]) {
  const part = { id: "part", edit };
  assertValid(validPart, part);
  assertValid(validTwoMutation, { ChangePart: part });
}
assert.equal(validPart({ id: "part", edit: { kind: "priority", expected: 0, replacement: "high" } }), false);
assert.equal(validPart({ part: { id: "part" } }), false);

const three = sub("🧊️3d");
const threeMutations = join(three, "🧬️schema/🧬️mutations");
const fixtures = join(three, "🧪️tests/🧫️fixtures/🧬️mutations");
const shapeFixture = join(fixtures, "🛠️change-container/🛠️edits");
const validContainer = ajv.compile(read(threeMutations, "🛠️change-container/🧬️schema/🔣️.json"));
const validThreeMutation = ajv.compile(read(threeMutations, "🔣️.json"));
const { mutation, ...shape } = read(shapeFixture, "🦠️mutation/🔣️.json");
assertValid(validContainer, shape);
assertValid(validThreeMutation, { mutation, ...shape });
assert.equal(validContainer({ id: shape.id, shape: shape.shape }), false);
assert.equal(validContainer({ ...shape, obstacles: [] }), false);

const validDiff = ajv.compile(read(three, "🧬️schema/🔺️diff/🔣️.json"));
for (const fixture of [shapeFixture, join(fixtures, "📐️resize-container/📐️resize")]) {
  assertValid(validDiff, read(fixture, "🔺️diff/🔣️.json"));
}
console.log("PASS Ajv payload and aggregate contracts for guarded 2D fields, guarded 3D shapes and both sparse target diffs");
