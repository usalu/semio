const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { Box3, Quaternion, Vector3 } = require(path.resolve("node_modules/three"));
const data = JSON.parse(fs.readFileSync(process.argv[2], "utf8")).meshProjection;
const q = new Quaternion(...data.rotation);
for (const copy of data.copies) {
  const box = new Box3();
  const translation = new Vector3(...copy.translation);
  for (let at=0; at<data.vertices.length; at+=3) {
    box.expandByPoint(new Vector3(...data.vertices.slice(at, at+3)).applyQuaternion(q).add(translation));
  }
  for (const [actual, expected] of [[box.min.toArray(), copy.min], [box.max.toArray(),copy.max]]) {
    assert(actual.every((value,axis) => Math.abs(value-expected[axis])<1e-10));
  }
}
console.log("Three.js independently confirms rotated mesh bounds at both placements.");
