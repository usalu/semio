import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Vector3 } from "three";
const cases = JSON.parse(readFileSync(new URL("./🗑️generated/linework-f64.json", import.meta.url), "utf8"));
assert.ok(cases.length >= 5000);
const view = new DataView(new ArrayBuffer(8));
for (const row of cases) {
  const value = row.payload.edges[0].curve.origin[2];
  view.setFloat64(0, value, false);
  assert.equal(view.getBigUint64(0, false).toString(16).padStart(16, "0"), row.bits);
  assert.ok(Object.is(new Vector3(0, 0, value).z, value));
}
console.log(`PASS ${cases.length} live linework f64 values round-trip bit-for-bit in JS and Three.js`);
