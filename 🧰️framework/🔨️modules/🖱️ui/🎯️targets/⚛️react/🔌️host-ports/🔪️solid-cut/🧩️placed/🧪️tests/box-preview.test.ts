import { expect, test } from "bun:test";
import * as THREE from "three";
import fixture from "../../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🧪️tests/multi-bore-preview.json";
import { snapshot, valid } from "../box-difference.ts";
import { Slices } from "../../../🖋️drawing/⏱️slices/🟦️.ts";
import type { ExactCutWorkerResult } from "../../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";

function preview(): ExactCutWorkerResult {
  return {
    certificate: { ...fixture.certificate, family: "multi-bore" }, labels: fixture.labels,
    positions: Float32Array.from([0, 0, 0, 1, 0, 0, 0, 1, 0]),
    normals: Float32Array.from([0, 0, 1, 0, 0, 1, 0, 0, 1]),
    indices: Uint32Array.from([0, 1, 2, 0, 1, 2, 0, 1, 2]),
    faceIds: Uint32Array.from(fixture.faceIds), triangleSources: Uint8Array.from(fixture.triangleSources),
    edgePositions: Float32Array.from(fixture.edgeIds.flatMap(() => [0, 0, 0, 1, 0, 0])),
    edgeIds: Uint32Array.from(fixture.edgeIds), edgeSeams: Uint8Array.from(fixture.edgeSeams),
    edgeSources: Uint8Array.from(fixture.edgeSources), edgeFeatures: Uint8Array.from(fixture.edgeFeatures),
    vertexIds: Uint32Array.from([0, 1, 2]),
  };
}

test("bounded preview retains ownership and validates family and geometry", async () => {
  const input = preview(), captured = snapshot(input, 1000)!;
  expect(captured).toBeDefined();
  expect(snapshot(input, 8)).toBeUndefined();
  input.positions[0] = 2;
  expect(captured.positions[0]).toBe(0);
  expect(new THREE.Triangle(new THREE.Vector3(0, 0, 0), new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 1, 0)).getArea()).toBe(0.5);
  expect(await valid(captured, new Slices(), [3, 3, 3], 2, "multi-bore")).toBe(true);
  expect(await valid(captured, new Slices(), [3, 3, 3], 2)).toBe(false);
  const outside = snapshot(captured, 1000)!; outside.positions[0] = 4;
  expect(await valid(outside, new Slices(), [3, 3, 3], 2, "multi-bore")).toBe(false);
  const degenerate = snapshot(captured, 1000)!; degenerate.indices[1] = degenerate.indices[0]!;
  expect(await valid(degenerate, new Slices(), [3, 3, 3], 2, "multi-bore")).toBe(false);
  const orthogonal: ExactCutWorkerResult = { ...snapshot(captured, 1000)!, certificate: { ...captured.certificate!, family: "orthogonal" }, edgeSeams: new Uint8Array(captured.edgeSeams.length) };
  expect(await valid(orthogonal, new Slices(), [3, 3, 3], 2)).toBe(true);
  expect(await valid(orthogonal, new Slices(), [3, 3, 3], 2, "multi-bore")).toBe(false);
});
