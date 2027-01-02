import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Matrix4, Vector3 } from "three";

const vectors = JSON.parse(await readFile(new URL("./bim-ifc-column-frame-vectors.json", import.meta.url), "utf8"));
const matrix = (v: any) => new Matrix4().makeRotationZ(v.yaw * Math.PI / 180).setPosition(...v.origin);
const near = (a: number,b: number) => assert.ok(Math.abs(a-b) < 1e-6, `expected ${b}, got ${a}`);
for (const v of vectors.cases) {
  const product = matrix(v.product), solid = product.clone().multiply(matrix(v.solid)), frame = solid.clone().multiply(matrix(v.profile));
  const direction = new Vector3(...v.direction).transformDirection(solid);
  const normal = new Vector3(0,0,1).transformDirection(frame);
  const supported = Math.abs(direction.x) < 1e-9 && Math.abs(direction.y) < 1e-9 && Math.abs(direction.z) > 1 - 1e-9 &&
    Math.abs(normal.x) < 1e-9 && Math.abs(normal.y) < 1e-9 && normal.z > 0;
  assert.equal(supported, v.expected !== null, v.name);
  if (!supported) continue;
  const point = new Vector3().setFromMatrixPosition(frame);
  near(point.x,v.expected.position[0]); near(point.y,v.expected.position[1]); near(point.z - (direction.z < 0 ? v.depth : 0),v.expected.base);
  const x = new Vector3(1,0,0).transformDirection(frame);
  near(Math.atan2(x.y,x.x) * 180 / Math.PI,v.expected.rotation);
  near(v.depth,v.expected.height);
}
console.log("three.js matched " + vectors.cases.length + " column frame vectors");
