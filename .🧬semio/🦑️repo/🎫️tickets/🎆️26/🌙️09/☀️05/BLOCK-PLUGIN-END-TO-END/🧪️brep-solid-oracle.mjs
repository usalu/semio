import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(process.cwd() + "/package.json");
const { glMatrix, mat4, vec3 } = require("gl-matrix");
glMatrix.setMatrixArrayType(Array);
const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json", "utf8"));
const { vertices, faces } = fixture.topology;

const coordinateTransform = mat4.fromValues(
  0.001, 0, 0, 0,
  0, 0, -0.001, 0,
  0, 0.001, 0, 0,
  0, 0, 0, 1,
);
const projected = vertices.map(vertex => vec3.transformMat4(vec3.create(), vertex, coordinateTransform));
for (const [index, vertex] of projected.entries()) {
  const expected = fixture.expected.previewVerticesMetresYUp[index];
  assert.ok(vec3.distance(vertex, expected) < 1e-12);
}
assert.deepEqual(faces.map(face => face.id), fixture.expected.faceIds);
function signedVolume(points) {
  const translated = points.map(vertex => vec3.subtract(vec3.create(), vertex, points[0]));
  return faces.reduce((volume, face) => {
    const [a, b, c] = face.vertices.map(index => translated[index]);
    return volume + vec3.dot(a, vec3.cross(vec3.create(), b, c)) / 6;
  }, 0);
}

assert.ok(Math.abs(signedVolume(projected) - fixture.expected.volumeCubicMetres) < 1e-20);
const coplanar = fixture.topology.coplanarVertices.map(vertex => vec3.transformMat4(vec3.create(), vertex, coordinateTransform));
assert.equal(signedVolume(coplanar), 0);

function inspectEdges(triangles) {
  const uses = new Map();
  for (const { vertices: ring } of triangles) {
    for (const [index, start] of ring.entries()) {
      const end = ring[(index + 1) % ring.length];
      const edge = start < end ? [start, end] : [end, start];
      const directions = uses.get(edge.join(",")) ?? [];
      directions.push(start < end);
      uses.set(edge.join(","), directions);
    }
  }
  return {
    distinct: uses.size,
    open: Array.from(uses.values()).filter(directions => directions.length === 1).length,
    conflicted: Array.from(uses.values()).filter(directions => directions.length === 2 && directions[0] === directions[1]).length,
  };
}

assert.deepEqual(inspectEdges(faces), { distinct: fixture.expected.closedEdgeCount, open: 0, conflicted: 0 });
const reversed = [{ ...faces[0], vertices: faces[0].vertices.toReversed() }, ...faces.slice(1)];
assert.equal(inspectEdges(reversed).conflicted, 3);
assert.equal(inspectEdges(faces.slice(1)).open, 3);
assert.notEqual(fixture.sourceId, fixture.owner.childId);
assert.notEqual(fixture.representationId, fixture.owner.childId);
console.log("Closed solid fixture passed frame, signed volume, edge-use and distinct identity checks");
