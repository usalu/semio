import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Matrix4, Vector3 } from "three";
const cases = JSON.parse(readFileSync(new URL("./🧫️axis-linework-cases.json", import.meta.url), "utf8"));
const results = JSON.parse(readFileSync(new URL("./🗑️generated/axis-linework.json", import.meta.url), "utf8"));
const matrix = new Matrix4().set(.001,0,0,0, 0,0,.001,0, 0,-.001,0,0, 0,0,0,1);
assert.equal(results.length, cases.filter((row: any) => row.accepted).length);
for (const row of cases.filter((entry: any) => entry.accepted)) {
  const match = results.filter((result: any) => result.name === row.name);
  assert.equal(match.length, 1);
  const { version, edges } = match[0].payload;
  assert.equal(version, 1); assert.equal(edges.length, 1);
  const curve = edges[0].curve;
  assert.equal(curve.kind, "line"); assert.deepEqual(curve.range, [0,1]);
  const start = new Vector3(...row.start).applyMatrix4(matrix), end = new Vector3(...row.end).applyMatrix4(matrix);
  const actual = new Vector3(...curve.origin), finish = actual.clone().add(new Vector3(...curve.direction));
  assert.ok(actual.distanceTo(start) < 1e-14, row.name);
  assert.ok(finish.distanceTo(end) < 1e-14, row.name);
}
console.log("PASS transformed accepted source lines against independent Three.js endpoints");
