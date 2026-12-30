const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const root = path.join("✏️s", "🔌️plugins", "🪺️nest", "🗿️artifacts");
const facet = path.join("🏅️standards", "🔖️1", "🪆️subsets", "✳️any", "🧬️schema", "🧬️mutations");
const read = (artifact, leaf) => JSON.parse(fs.readFileSync(path.join(root, artifact, facet, leaf, "🧬️schema", "🔣️.json"), "utf8"));
const ajv = new Ajv({ strict: false, validateFormats: false });
const atomicLinear = ajv.compile(read("◻️2d", "📏️change-linear"));
const atomicResize = ajv.compile(read("🧊️3d", "📐️resize-container"));
const initial = {curve: [[0, 0], [4, 0], [4, 6]], elements: [{partId: "beam", copy: 0, start: [0, 0], end: [3, 0]}], gap: 0};
const next = {...initial, curve: [[0, 0], [4, 0], [4, 9]]};
const box = {kind: "box", width: 10, depth: 20, height: 30};
const resized = {id: "target", expected: box, shape: {...box, width: 15}};
assert(atomicLinear({expected: initial, replacement: next}), JSON.stringify(atomicLinear.errors));
assert(atomicResize(resized), JSON.stringify(atomicResize.errors));
for (const value of [
  {replacement: next},
  {expected: initial, replacement: {...next, curve: [[0, 0]]}},
  {expected: initial, replacement: {...next, gap: -1}},
  {expected: initial, replacement: {...next, elements: [{...next.elements[0], pinnedDistance: -1}]}},
]) assert(!atomicLinear(value));
for (const value of [
  {id: resized.id, shape: resized.shape},
  {...resized, id: 1},
  {...resized, shape: {...box, height: 0}},
  {...resized, shape: {...box, label: "extra"}},
]) assert(!atomicResize(value));
console.log("Both shape-specific mutation schemas accepted their canonical payloads and rejected eight invalid payloads.");
