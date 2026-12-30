import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const { BoxGeometry, CylinderGeometry, Vector3 } = require("three");
const fixture = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🧊️target-shapes/🔣️.json";

function extent(shape) {
  const mesh = shape.kind === "box"
    ? new BoxGeometry(shape.width, shape.height, shape.depth)
    : new CylinderGeometry(shape.radius, shape.radius, shape.height, 32);
  mesh.computeBoundingBox();
  return mesh.boundingBox.getSize(new Vector3());
}

for (const { initial, expected, footprint, select } of JSON.parse(readFileSync(fixture, "utf8")).cases) {
  const before = extent(initial);
  const after = extent(expected);
  assert.equal(after.y, before.y);
  assert.deepEqual([after.x, after.z], footprint);
  const shorterEdge = Math.min(before.x, before.z);
  assert.deepEqual(footprint, [shorterEdge, shorterEdge]);
  assert.equal(expected.kind, select);
}
console.log("Three.js confirmed both editable target transitions.");
