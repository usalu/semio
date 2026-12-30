import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync(new URL("./measurement-ownership.json", import.meta.url), "utf8"));
for (const row of fixture.cases) {
  const match = Object.keys(fixture.binding).every(key => row[key] === fixture.binding[key]);
  assert.equal(match ? row.status : "refused", row.expected, row.name);
}
console.log(`measurement ownership contract: ${fixture.cases.length} scenarios passed`);
