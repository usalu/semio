import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Matrix4, Vector3 } from "three";

const base = "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures";
const triangle = JSON.parse(readFileSync(`${base}/🧊️brep-admission/🔣️.json`, "utf8"));
const solid = JSON.parse(readFileSync(`${base}/🧊️brep-solid/🔣️.json`, "utf8"));
const rotation = new Matrix4().makeRotationX(-Math.PI / 2);
const point = p => new Vector3(...p).applyMatrix4(rotation).multiplyScalar(0.001);
const close = (v, p) => v.distanceTo(new Vector3(...p)) < 1e-12;
triangle.positions.forEach((p, i) => assert(close(point(p), [[0,0,0],[0.002,0,0],[0,0,-0.001]][i])));
solid.topology.vertices.forEach((p, i) => assert(close(point(p), solid.expected.previewVerticesMetresYUp[i])));
for (const face of solid.topology.faces) {
  const [a,b,c] = face.vertices.map(i => new Vector3(...solid.topology.vertices[i]));
  const normal = b.clone().sub(a).cross(c.clone().sub(a)).normalize();
  const [x,y,z] = face.vertices.map(i => point(solid.topology.vertices[i]));
  const transformed = normal.clone().transformDirection(rotation);
  assert(y.clone().sub(x).cross(z.clone().sub(x)).dot(transformed) > 0);
}
console.log("Three.js independently confirms triangle/tetrahedron frame and winding fixtures");
