import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const { default: Ajv } = createRequire(resolve("package.json"))("ajv");
const ajv = new Ajv({ strict: false, validateFormats: false, allErrors: true });
const folder = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const read = (file) => JSON.parse(readFileSync(join(folder, file), "utf8"));
const mutation = ajv.compile(read("🧬️schema/🧬️mutations/📐️change-stock/🧬️schema/🔣️.json"));
const aggregate = ajv.compile(read("🧬️schema/🧬️mutations/🔣️.json"));
const schema = read("🧬️schema/🔺️diff/🔣️.json");
const patch = ajv.compile({ $ref: "#/definitions/StockPatch", definitions: schema.definitions });
const valid = (validate, doc) => assert.equal(validate(doc), true, JSON.stringify(validate.errors));
const rect = { Rectangle: { width: 400, height: 100 } };
const shape = { Contour: { start: [0, 0], segments: [{ Line: { to: [10, 0] } }, { Line: { to: [0, 10] } }] } };
const transitions = [
  ["label", null, "Birch"], ["outline", rect, shape], ["holes", [], [shape.Contour]], ["zones", [], []],
  ["cost", 10, 25], ["material", "pine", null], ["thickness", null, 2], ["grainDegrees", 10, null],
  ["remnant", false, true], ...["Left", "Right", "Top", "Bottom"].map((edge) => ["margin" + edge, 2, 4]),
];
for (const [kind, expected, replacement] of transitions) {
  const change = { id: "board", edit: { kind, expected, replacement } };
  valid(mutation, change);
  valid(aggregate, { ChangeStock: change });
  assert.equal(mutation({ ...change, edit: { ...change.edit, expected: undefined } }), false);
  assert.equal(mutation({ ...change, edit: { ...change.edit, outline: rect } }), false);
}
valid(patch, { margin: { left: 3 } });
valid(patch, { margin: { top: 4, bottom: 1 } });
assert.equal(patch({ margin: { size: 3 } }), false);
assert.equal(mutation({ id: "board", edit: { kind: "quantity", expected: 2, replacement: 4 } }), false);
assert.equal(aggregate({ ChangeStock: { stock: {} } }), false);
console.log("Passed Ajv checks for 13 guarded stock fields, aggregate payloads and margin-side diffs.");
