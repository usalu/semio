const { readFileSync } = require("node:fs");
const assert = require("node:assert/strict");
const cases = JSON.parse(readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔺️diff/🧭️child-coordinates/🔣️.json", "utf8"));
function oracle(c) {
  const removed = new Set(), modified = new Set(), added = new Set();
  for (const i of c.removed) {
    if (i >= c.base) return ["missing-target", null];
    if (removed.has(i)) return ["duplicate-target", null];
    removed.add(i);
  }
  for (const [i, kind] of c.modified) {
    if (i >= c.base) return ["missing-target", null];
    if (removed.has(i)) return ["conflicting-target", null];
    if (modified.has(i)) return ["duplicate-target", null];
    modified.add(i);
    if (kind === "none") return ["invalid-replacement", null];
    if (kind === "nested") return ["kind-mismatch", i];
  }
  const length = c.base - removed.size + c.added.length;
  for (const i of c.added) {
    if (i >= length || added.has(i)) return ["invalid-index", null];
    added.add(i);
  }
  return [null, null];
}
for (const c of cases) assert.deepEqual(oracle(c), [c.error, c.path]);
console.log(`independent coordinate oracle: ${cases.length} cases passed`);
