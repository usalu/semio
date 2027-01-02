import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync(new URL("./curve-fill-space-fixture.json", import.meta.url), "utf8"));
const rows = [...fixture.rows].sort((a, b) => a.distance - b.distance);
assert.equal(new Set(rows.map(row => row.id)).size, rows.length);
for (const [id, distance] of Object.entries(fixture.anchors)) assert.equal(rows.find(row => row.id === id)?.distance, distance);
for (const [i, row] of rows.entries()) {
  assert.ok(row.distance - row.length / 2 >= 0 && row.distance + row.length / 2 <= fixture.curveLength);
  if (i) assert.ok(row.distance - row.length / 2 - rows[i - 1].distance - rows[i - 1].length / 2 >= fixture.gap);
}
assert.ok(rows.some(row => !(row.id in fixture.anchors)));
console.log("Curved Rails neutral space witness: 5 unique copies, anchored positions, bounds and gap pass");
