const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const _ = require("lodash");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️native-range-revalidation.json")));
for (const row of law.cases) {
  assert.equal(_.isEqual(row.original, row.observed), row.accepted, row.name);
}
for (const row of law.bodyCases) {
  assert.equal(_.every([row.urlAndRange, row.length, row.identity], Boolean), row.accepted, row.name);
}
console.log(`lodash identity and body revalidation: ${law.cases.length + law.bodyCases.length} cases passed`);
