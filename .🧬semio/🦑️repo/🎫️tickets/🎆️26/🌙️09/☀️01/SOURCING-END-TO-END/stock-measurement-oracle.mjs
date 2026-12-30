import fs from "node:fs";
import assert from "node:assert/strict";
import { Box3, Vector3 } from "three";
const rows = JSON.parse(fs.readFileSync("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔁️transfer/🧪️tests/🔬️unit/measurement.json", "utf8"));
for (const row of rows) {
  if (!row.bounds) { assert.equal(row.size, null); assert.equal(row.volume, 0); continue; }
  const size = new Box3(new Vector3(...row.bounds[0]), new Vector3(...row.bounds[1])).getSize(new Vector3());
  assert.deepEqual(size.toArray(), row.size);
  assert.equal(size.x * size.y * size.z, row.volume);
}
console.log(`Three.js bounds and box volume oracle: ${rows.length} fixtures passed`);
