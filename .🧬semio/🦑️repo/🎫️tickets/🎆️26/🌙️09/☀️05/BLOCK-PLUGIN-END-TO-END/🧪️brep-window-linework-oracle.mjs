import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { Vector3 } from "three";

const law = JSON.parse(readFileSync(new URL("./🧫️window-linework-source.json", import.meta.url), "utf8"));

export function verifyWindowBrepLines(bytes, manifest, binaryStart, carrier) {
  assert.equal(createHash("sha256").update(carrier).digest("hex"), law.sourceSha256);
  assert.equal(carrier.toString("ascii", 0, 4), "SBRP");
  assert.deepEqual([...carrier.subarray(4, 7)], [1, 1, 2]);
  assert.equal(carrier.toString("utf8", 13, 13 + carrier.readUInt16LE(7)), law.sourceId);
  assert.equal(13 + carrier.readUInt16LE(7) + carrier.readUInt32LE(9), carrier.length);
  const name = "SEMIO_brep_topology";
  assert.ok(manifest.extensionsUsed.includes(name), "Window exact BRep linework is missing");
  const sourceIndex = manifest.extensions.SEMIO_brep.bufferView;
  const drawingIndex = manifest.extensions[name].bufferView;
  assert.notEqual(drawingIndex, sourceIndex);
  const source = manifest.bufferViews[sourceIndex], drawing = manifest.bufferViews[drawingIndex];
  const sourceOffset = source.byteOffset ?? 0, offset = drawing.byteOffset ?? 0;
  assert.equal(source.buffer, 0); assert.equal(drawing.buffer, 0); assert.equal(offset % 4, 0);
  assert.ok(offset >= sourceOffset + source.byteLength || sourceOffset >= offset + drawing.byteLength);
  assert.ok(source.byteLength > 0 && binaryStart + sourceOffset + source.byteLength <= bytes.length);
  assert.deepEqual(bytes.subarray(binaryStart + sourceOffset, binaryStart + sourceOffset + source.byteLength), carrier);
  assert.ok(drawing.byteLength > 0 && binaryStart + offset + drawing.byteLength <= bytes.length);
  const topology = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(binaryStart + offset, binaryStart + offset + drawing.byteLength)));
  assert.equal(topology.version, 1); assert.equal(topology.edges.length, law.edges.length);
  assert.equal(new Set(topology.edges.map(edge => edge.id)).size, law.edges.length);
  const vertices = law.sourceVertices.map(([x, y, z]) => new Vector3(x, z, -y));
  const pending = new Set(law.edges.map(([a, b]) => [Math.min(a,b),Math.max(a,b)].join(",")));
  assert.equal(pending.size, 24);
  const vertexId = values => {
    assert.ok(Array.isArray(values) && values.length === 3 && values.every(Number.isFinite));
    const point = new Vector3(...values), index = vertices.findIndex(vertex => vertex.distanceTo(point) < 1e-12);
    assert.ok(index >= 0, "Window line endpoint differs from the original");
    return index;
  };
  for (const { curve } of topology.edges) {
    assert.equal(curve.kind, "line"); assert.deepEqual(curve.range, [0,1]);
    assert.ok(Array.isArray(curve.direction) && curve.direction.length === 3 && curve.direction.every(Number.isFinite));
    const a=vertexId(curve.origin), b=vertexId(curve.origin.map((value, axis) => value + curve.direction[axis]));
    assert.ok(pending.delete([Math.min(a,b),Math.max(a,b)].join(",")), "Unexpected or repeated Window line");
  }
  assert.equal(pending.size, 0);
}
