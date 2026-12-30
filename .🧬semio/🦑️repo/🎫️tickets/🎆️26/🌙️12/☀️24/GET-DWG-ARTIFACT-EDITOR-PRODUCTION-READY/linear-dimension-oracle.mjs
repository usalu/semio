import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Vector3 } from "three";

const coordinates = point => new Vector3(...point, 0);
const rows = JSON.parse(await readFile(process.argv[2],"utf8"));
for (const row of rows) {
  const horizontal = row.orientation === "horizontal";
  const axis = coordinates(horizontal ? [1,0] : [0,1]);
  const placement = coordinates(row.placement);
  const projected = [row.first,row.second].map(point =>
    coordinates(point).sub(placement).projectOnVector(axis).add(placement));
  for (const [index,end] of projected.entries()) {
    assert.ok(end.distanceTo(coordinates(row.ends[index])) < 1e-8, row.id);
  }
  assert.ok(Math.abs(projected[0].distanceTo(projected[1])-row.measurement) < 1e-8,row.id);
}
console.log("Three.js verified "+rows.length+" linear dimension placements");
