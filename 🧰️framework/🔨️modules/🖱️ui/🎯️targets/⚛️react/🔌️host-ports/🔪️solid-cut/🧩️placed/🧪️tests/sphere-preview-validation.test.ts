import { expect, test } from "bun:test";
import * as THREE from "three";
import fixture from "./sphere-preview-validation.json";
import { validateSpherePreview, type PreviewSphere } from "../sphere-preview-validation.ts";
import type { ExactCutWorkerResult } from "../../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import type { Slices } from "../../../🖋️drawing/⏱️slices/🟦️.ts";

const input = (): ExactCutWorkerResult => ({
  positions: Float32Array.from(fixture.positions), normals: Float32Array.from(fixture.normals), indices: Uint32Array.from(fixture.indices),
  vertexIds: Uint32Array.from(fixture.vertexIds), faceIds: Uint32Array.from(fixture.faceIds), triangleSources: Uint8Array.from(fixture.triangleSources),
  edgePositions: Float32Array.from(fixture.edgePositions), edgeIds: Uint32Array.from(fixture.edgeIds), edgeSeams: Uint8Array.from(fixture.edgeSeams),
  certificate: { ...fixture.certificate, family: "sphere" }, labels: fixture.labels,
  sphereRim: { ...fixture.sphereRim, center: fixture.sphereRim.center as [number, number, number], normal: fixture.sphereRim.normal as [number, number, number] },
});
const stock = fixture.stock as PreviewSphere, cutter = fixture.cutter as PreviewSphere;
const slices = { due: () => false, pause: async () => {} } as unknown as Slices;

test("physical intersection fixture agrees with Three.js and validates", async () => {
  const a = new THREE.Sphere(new THREE.Vector3(...stock.center), stock.radius);
  const b = new THREE.Sphere(new THREE.Vector3(...cutter.center), cutter.radius);
  for (let i = 0; i < 4; i++) {
    const p = new THREE.Vector3().fromArray(fixture.positions, i * 3);
    expect(Math.abs(p.distanceTo(a.center) - a.radius)).toBeLessThan(1e-12);
    expect(Math.abs(p.distanceTo(b.center) - b.radius)).toBeLessThan(1e-12);
  }
  expect(await validateSpherePreview(input(), stock, cutter, slices)).toBe(true);
});

test("rejects malformed or geometrically inconsistent native previews", async () => {
  const base = input(), badRim = { ...base.sphereRim!, radius: 0.2 };
  const wrongWinding = input(); [wrongWinding.indices[0], wrongWinding.indices[1]] = [wrongWinding.indices[1]!, wrongWinding.indices[0]!];
  const missingTriangle = { ...base, indices: base.indices.slice(3), faceIds: base.faceIds.slice(1), triangleSources: base.triangleSources.slice(1) };
  const badSurface = input(); badSurface.positions[12] = -0.5;
  const badEdge = input(); badEdge.edgePositions[0] = 0.1;
  const nonfinite = input(); nonfinite.normals[0] = NaN;
  const cases: Record<string, ExactCutWorkerResult> = { "rim-radius": { ...base, sphereRim: badRim }, "rim-axis": { ...base, sphereRim: { ...base.sphereRim!, normal: [Math.sqrt(0.99999), Math.sqrt(0.00001), 0] } }, winding: wrongWinding, "open-mesh": missingTriangle, "off-surface": badSurface, "rim-edge": badEdge, nonfinite,
    "bad-label": { ...base, certificate: { ...base.certificate, solidLabel: "0" } }, "wrong-role": { ...base, triangleSources: new Uint8Array(base.triangleSources.length) } };
  for (const name of fixture.rejected) expect(await validateSpherePreview(cases[name]!, stock, cutter, slices)).toBe(false);
});

test("honors cancellation before validation", async () => {
  const controller = new AbortController(); controller.abort();
  await expect(validateSpherePreview(input(), stock, cutter, { ...slices, signal: controller.signal })).rejects.toThrow();
});

test("honors cancellation during manifold verification", async () => {
  const result = input();
  const controller = new AbortController();
  const beforeEdgeCheck = result.vertexIds.length + result.faceIds.length;
  const abortOn = beforeEdgeCheck + result.edgeIds.length + 1;
  let slice = 0;
  const cancellable = {
    signal: controller.signal,
    due: () => ++slice === abortOn,
    pause: async () => {
      controller.abort();
      controller.signal.throwIfAborted();
    },
  } as unknown as Slices;
  await expect(validateSpherePreview(result, stock, cutter, cancellable)).rejects.toThrow();
  expect(slice).toEqual(abortOn);
});

test("validates the native primitive stream without relying on fabricated vertex labels", async () => {
  const base = input(), { unlabeledVertex, auxiliaryVertices } = fixture.primitiveStream;
  const xyz = (stream: Float32Array, index: number) => Array.from(stream.subarray(index * 3, index * 3 + 3));
  const triangles = Array.from(base.indices);
  const native: ExactCutWorkerResult = {
    ...base,
    positions: Float32Array.from([...triangles, ...auxiliaryVertices].flatMap(index => xyz(base.positions, index))),
    normals: Float32Array.from([...triangles.flatMap(index => xyz(base.normals, index)), ...auxiliaryVertices.flatMap(() => [0, 0, 0])]),
    indices: Uint32Array.from(triangles, (_, index) => index),
    vertexIds: Uint32Array.from([...triangles.map(() => unlabeledVertex), ...auxiliaryVertices.keys()]),
  };
  expect(await validateSpherePreview(native, stock, cutter, slices)).toBe(true);
  const auxiliaryReference = { ...native, indices: native.indices.slice() };
  auxiliaryReference.indices[0] = triangles.length;
  expect(await validateSpherePreview(auxiliaryReference, stock, cutter, slices)).toBe(false);
  const brokenSeam = { ...native, positions: native.positions.slice() };
  brokenSeam.positions[0] = brokenSeam.positions[0]! + 0.0000001;
  expect(await validateSpherePreview(brokenSeam, stock, cutter, slices)).toBe(false);
  const mixedLabels = { ...native, vertexIds: native.vertexIds.slice() };
  mixedLabels.vertexIds[1] = 4;
  expect(await validateSpherePreview(mixedLabels, stock, cutter, slices)).toBe(false);
});
