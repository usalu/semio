/** 🧊️ Checks the scene fixture's bounds and visible faults with Three.js. */

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const dimensions = ({ width, depth, height }) => [width, depth, height];
const box = (size) => new Box3(new Vector3(), new Vector3(...size));

function posed(size, { x, y, z, qx, qy, qz, qw }) {
  const matrix = new Matrix4().compose(new Vector3(x, y, z), new Quaternion(qx, qy, qz, qw), new Vector3(1, 1, 1));
  return box(size).applyMatrix4(matrix);
}

for (const test of fixture.bounds) {
  const { min, max } = posed(test.size, test.pose);
  const bounds = [min.toArray(), max.toArray()];
  [test.min, test.max].forEach((side, index) => {
    assert.ok(side.every((coordinate, axis) => Math.abs(coordinate - bounds[index][axis]) < 1e-6), test.id);
  });
}

const visible = new Set(fixture.preview.loaded);
const faulty = fixture.preview.placements.flatMap((row) => {
  const id = `${row.partId}#${row.copy}`;
  const part = fixture.document.parts.find((part) => part.id === row.partId);
  const container = fixture.document.containers.find((container) => container.id === row.containerId);
  return visible.has(id) && !box(dimensions(container.shape)).containsBox(posed(dimensions(part.shape), row.pose)) ? [id] : [];
});
assert.deepEqual(faulty, fixture.preview.faulty);
const edit = fixture.previewEdit;
const moved = new Vector3(edit.candidateX, 0, 0).addScaledVector(new Vector3(edit.sceneDeltaX, 0, 0), 1000);
assert.equal(moved.x, edit.movedX);
console.log("Three.js agrees with the scene fixture");

const lookup = fixture.binLookup;
const offsets = lookup.copies.flatMap(copy => {
  const bin = lookup.bins.find(bin => bin.containerId === "c" && bin.copy === copy);
  return bin ? [new Vector3(bin.x, 0, 0).x] : [];
});
assert.deepEqual(offsets, lookup.offsets);
