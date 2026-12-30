const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require(path.resolve("node_modules/ajv"));
const base = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const json = file => JSON.parse(fs.readFileSync(path.join(base, file), "utf8"));
const {initial, resize, invalid} = json("🧪️tests/🧫️fixtures/resize-stock.json");
const ajv = new Ajv({strict: false, validateFormats: false});
const aggregate = ajv.compile(json("🔣️.json"));
const leaf = ajv.compile(json("📏️resize-stock/🧬️schema/🔣️.json"));
const value = {id: "board", expected: initial, rectangle: resize};
assert(leaf(value), JSON.stringify(leaf.errors));
assert(aggregate({ResizeStock: value}), JSON.stringify(aggregate.errors));
for (const bad of [{...value, rectangle: invalid}, {...value, expected: null}, {...value, id: ""}, {...value, label: "unexpected"}]) {
  assert(!leaf(bad));
  assert(!aggregate({ResizeStock: bad}));
}
console.log("Ajv validated the conditional planar stock resize leaf and aggregate.");
