/** 🧪️ Independently checks the neutral Drawing borrowed-receipt scenarios. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const path = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧵️retained/drawing-pair.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
assert.equal(fixture.contractWork, 2);
for (const row of fixture.cases) {
  const action = row.actionWork !== null;
  assert.equal(action ? Math.max(row.borrowWork, row.actionWork) : row.borrowWork, row.fuel);
  assert.equal(Math.max(1, action ? 1 : 0), row.items);
  assert.equal(5 + (action ? 7 : 0), row.bytes);
  assert.ok(row.fuel <= 1);
}
assert.ok(fixture.cases.some(row => row.borrowWork + (row.actionWork ?? 0) > row.fuel));
assert.ok(fixture.cases.some(row => row.actionWork === null));
console.log(`validated ${fixture.cases.length} independent Drawing receipt cases`);
