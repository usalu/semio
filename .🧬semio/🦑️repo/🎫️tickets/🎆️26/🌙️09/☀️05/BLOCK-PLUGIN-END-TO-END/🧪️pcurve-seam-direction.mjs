import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Quaternion, Vector3 } from "three";

const path = process.argv[2];
const axis = new Vector3(0, 0, 1);
const base = new Vector3(2, 0, 0);
const rows = new Map(readFileSync(path, "utf8").trim().split("\n").map(line => {
  const [name, ...angles] = line.split("\t");
  return [name, angles.map(Number)];
}));
const forward = rows.get("ascending");
const reverse = rows.get("descending");
assert.deepEqual(reverse, [...forward].reverse());
for (const [name, angles] of rows) {
  const [start, seam, finish] = angles;
  const direction = Math.sign(finish - start);
  assert.equal((seam - start) * direction > 0 && (finish - seam) * direction > 0, true, name);
  const vectors = angles.map(angle => base.clone().applyQuaternion(new Quaternion().setFromAxisAngle(axis, angle)));
  assert.equal(vectors[1].distanceTo(base), 0);
  assert.equal(Math.sign(vectors[0].y), -direction);
  assert.equal(Math.sign(vectors[2].y), direction);
  assert.ok(Math.abs(vectors[0].angleTo(vectors[1]) + vectors[1].angleTo(vectors[2]) - 0.6) < 1e-12);
}
console.log("Ascending and descending seam vectors agree with independent Three.js rotations.");
