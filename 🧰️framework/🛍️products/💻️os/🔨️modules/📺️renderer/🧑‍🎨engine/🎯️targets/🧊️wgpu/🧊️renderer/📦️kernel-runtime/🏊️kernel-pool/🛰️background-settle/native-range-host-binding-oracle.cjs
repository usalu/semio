const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const _ = require("lodash");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "native-range-host-binding.json")));
for (const row of law.cases) {
  const valid = _.every([row.ticket === "same", row.registered === "same", row.effect === "same", row.positive], Boolean);
  assert.equal(valid, row.valid, row.name);
}
console.log(`lodash host lease/source binding: ${law.cases.length} cases passed`);
