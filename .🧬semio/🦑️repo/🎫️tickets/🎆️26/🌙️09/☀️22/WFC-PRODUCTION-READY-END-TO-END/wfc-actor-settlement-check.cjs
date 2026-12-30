const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const Ajv = require("ajv");
const schema = JSON.parse(fs.readFileSync(path.join(__dirname, "wfc-actor-settlement.schema.json")));
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "wfc-actor-settlement-cases.json")));
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.ok(validate(cases), JSON.stringify(validate.errors));
const malformed = structuredClone(cases); malformed[0].events[0].count = 0;
assert.equal(validate(malformed), false);
for (const row of cases) {
  const cells = new Set(), ranges = []; let state = "active", count = 0;
  for (const e of row.events) {
    if (e.kind === "offer" && state === "active" && e.source === "owned" && e.first + e.count <= row.total) {
      const duplicate = ranges.some(([first,count]) => first === e.first && count === e.count);
      const overlap = ranges.some(([first,count]) => first < e.first + e.count && e.first < first + count);
      if (!overlap || duplicate) { if (!duplicate) ranges.push([e.first,e.count]); for (let i=e.first; i<e.first+e.count; i++) cells.add(i); }
    } else if (e.kind === "settle" && state === "active") state=e.outcome;
    else if (e.kind === "revoke" && state !== "published") state="revoked";
    else if (e.kind === "publish" && e.result === "accept" && (state === "complete" || state === "partial") && cells.size === row.total) { state="published"; count++; }
  }
  assert.equal(count,row.published,row.id);
}
console.log(`Ajv schema and JavaScript model: ${cases.length} cases passed`);
