const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const _ = require("lodash");
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "initial-unset-roots-dec29.json"), "utf8"));
for (const c of cases) {
  const roots = _(c.fields).reject("default").reject(f => _.includes(c.givens, f.name)).map(f => [f.name, f.name]).value();
  assert.deepEqual(roots, c.roots);
}
console.log(`lodash oracle: ${cases.length} cases passed`);
