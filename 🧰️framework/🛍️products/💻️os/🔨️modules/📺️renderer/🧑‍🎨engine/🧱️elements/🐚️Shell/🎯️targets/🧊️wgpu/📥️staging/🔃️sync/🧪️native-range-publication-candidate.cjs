const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const _ = require("lodash");
const law = JSON.parse(fs.readFileSync(path.join(__dirname, "🧪️native-range-publication-candidate.json")));
for (const row of law.cases) {
  const conditions = _.at(row, ["current", "live", "actorReturned", "checkoutReturned", "owner", "actorIdentity", "body"]);
  assert.equal(_.every(conditions, Boolean), row.candidate, row.name);
  assert.equal(row.permit, false, row.name);
}
for (const row of law.hostCases) {
  assert.equal(_.every([row.lease, row.body], Boolean), row.matches);
}
console.log(`lodash publication and host lineage gate: ${law.cases.length + law.hostCases.length} cases passed`);
