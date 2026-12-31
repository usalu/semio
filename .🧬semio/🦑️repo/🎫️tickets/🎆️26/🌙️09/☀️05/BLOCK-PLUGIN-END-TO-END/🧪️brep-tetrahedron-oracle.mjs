import assert from "node:assert/strict";
import { Vector3 } from "three";

export function verifyTetrahedronTriangles(triangles, expected) {
  const vertices = expected.previewVerticesMetresYUp.map(([x, y, z]) => new Vector3(x, y, z));
  const points = triangles.flat();
  assert.ok(points.every(point => vertices.some(vertex => point.distanceTo(vertex) < 1e-8)));
  assert.ok(vertices.every(vertex => points.some(point => point.distanceTo(vertex) < 1e-8)));
  const [reference] = vertices;
  const volume = triangles.reduce((total, [a, b, c]) =>
    total + a.clone().sub(reference).dot(b.clone().sub(reference).cross(c.clone().sub(reference))) / 6, 0);
  assert.ok(Math.abs(volume - expected.volumeCubicMetres) < 1e-14);
}

export function verifyExactSimplexBrepLines(bytes, manifest, binaryStart, expectedVertices) {
  const name = "SEMIO_brep_topology";
  assert.ok(manifest.extensionsUsed.includes(name), "Exact BRep linework is missing");
  const sourceIndex = manifest.extensions.SEMIO_brep.bufferView;
  const drawingIndex = manifest.extensions[name].bufferView;
  assert.notEqual(drawingIndex, sourceIndex);
  const source = manifest.bufferViews[sourceIndex];
  const drawing = manifest.bufferViews[drawingIndex];
  const sourceOffset = source.byteOffset ?? 0;
  const drawingOffset = drawing.byteOffset ?? 0;
  assert.equal(drawing.buffer, 0);
  assert.equal(drawingOffset % 4, 0);
  assert.ok(drawingOffset >= sourceOffset + source.byteLength || sourceOffset >= drawingOffset + drawing.byteLength);
  const start = binaryStart + drawingOffset;
  const end = start + drawing.byteLength;
  assert.ok(drawing.byteLength > 0 && end <= bytes.length);
  const topology = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(start, end)));
  assert.equal(topology.version, 1);
  assert.ok(expectedVertices.length === 3 || expectedVertices.length === 4);
  const vertices = expectedVertices.map(point => new Vector3(...point));
  const pending = new Set(vertices.flatMap((_, a) => vertices.slice(a + 1).map((_, b) => [a, a + 1 + b].join(","))));
  assert.equal(topology.edges.length, pending.size);
  assert.equal(new Set(topology.edges.map(edge => edge.id)).size, pending.size);
  const vertexId = values => {
    assert.ok(Array.isArray(values) && values.length === 3 && values.every(Number.isFinite));
    const point = new Vector3(...values);
    const id = vertices.findIndex(vertex => vertex.distanceTo(point) < 1e-12);
    assert.ok(id >= 0, "Display endpoint differs from the exact source endpoint");
    return id;
  };
  for (const { curve } of topology.edges) {
    assert.equal(curve.kind, "line");
    assert.deepEqual(curve.range, [0, 1]);
    assert.ok(Array.isArray(curve.direction) && curve.direction.length === 3 && curve.direction.every(Number.isFinite));
    const a = vertexId(curve.origin);
    const b = vertexId(curve.origin.map((value, axis) => value + curve.direction[axis]));
    assert.ok(pending.delete([Math.min(a, b), Math.max(a, b)].join(",")), "Unexpected or repeated exact BRep edge");
  }
  assert.equal(pending.size, 0);
}
