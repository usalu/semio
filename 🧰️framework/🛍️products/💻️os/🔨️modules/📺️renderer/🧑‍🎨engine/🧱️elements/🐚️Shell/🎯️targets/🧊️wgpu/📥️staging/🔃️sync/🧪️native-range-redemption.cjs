const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const _ = require("lodash");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️native-range-redemption.json")));
for (const row of law.cases) {
  assert.equal(_.every([!row.redeemed, row.authorized, row.empty, row.funded], Boolean), row.move, row.name);
}
console.log(`lodash one-shot redemption: ${law.cases.length} cases passed`);
