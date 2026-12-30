import {strict as assert} from "node:assert";
import {Vector3} from "three";
import fixture from "./normal-range.fixture.json" with {type: "json"};

for (const row of fixture.cases) {
  const [x, y, z] = row.components.map(Math.fround);
  const squared = Math.fround(Math.fround(Math.fround(x*x) + Math.fround(y*y)) + Math.fround(z*z));
  const size = Math.fround(Math.sqrt(squared));
  const old = size < Math.fround(1e-8) ? [0, 0, 0] : [x, y, z].map(value => Math.fround(value * Math.fround(1 / size)));
  const expected = new Vector3(...row.reference as [number, number, number]).normalize();
  if (row.legacy === "zero") assert.ok(old.every(value => value === 0), row.name);
  if (row.legacy === "nonfinite") assert.ok(old.some(value => !Number.isFinite(value)), row.name);
  if (row.legacy === "direction") assert.ok(expected.distanceTo(new Vector3(...old as [number, number, number])) < 1e-6, row.name);
  console.log(JSON.stringify({name: row.name, previous: old.map(value => Number.isFinite(value) ? value : String(value)),
    expected: expected.toArray()}));
}
