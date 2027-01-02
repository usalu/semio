import { expect, test } from "bun:test";
import * as THREE from "three";
import type { ExactCutWorkerResult } from "../../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts";
import { Slices } from "../../../🖋️drawing/⏱️slices/🟦️.ts";
import { captureSpherePreview } from "../sphere-preview-validation.ts";
import { nativeSphereDifference } from "../sphere-difference.ts";
import type { PlacedCutModel } from "../🟦️.ts";
import fixture from "./sphere-preview-validation.json";

function preview(): ExactCutWorkerResult {
  return {
    certificate: { ...fixture.certificate, family: "sphere" }, labels: fixture.labels,
    positions: Float32Array.from(fixture.positions), normals: Float32Array.from(fixture.normals), indices: Uint32Array.from(fixture.indices),
    faceIds: Uint32Array.from(fixture.faceIds), triangleSources: Uint8Array.from(fixture.triangleSources), vertexIds: Uint32Array.from(fixture.vertexIds),
    edgePositions: Float32Array.from(fixture.edgePositions), edgeIds: Uint32Array.from(fixture.edgeIds), edgeSeams: Uint8Array.from(fixture.edgeSeams),
    sphereRim: { ...fixture.sphereRim, center: fixture.sphereRim.center as [number, number, number], normal: fixture.sphereRim.normal as [number, number, number] },
  };
}

function sources() {
  const origin = new THREE.Vector3(7, 2, 1);
  return [fixture.stock, fixture.cutter].map(({ center, radius }, role) => {
    const model = new THREE.Group();
    const material = new THREE.MeshBasicMaterial();
    const mesh = new THREE.Mesh(new THREE.SphereGeometry(radius, 16, 8), material);
    model.add(mesh);
    model.position.copy(origin).add(new THREE.Vector3().fromArray(center));
    model.updateMatrixWorld(true);
    const source: PlacedCutModel = { model, role: role ? "cutter" : "subject", hasBrep: true, exactGlb: Uint8Array.of(role + 1), sphere: {
      frame: mesh, band: { radius, frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } },
    } };
    return { source, mesh, release: () => { mesh.geometry.dispose(); material.dispose(); } };
  });
}

test("reconstructs the certified sphere rim and both source materials in the placed stock frame", async () => {
  const [stock, cutter] = sources();
  let calls = 0;
  try {
    const cut = await nativeSphereDifference(stock!.source, cutter!.source, 7, new Slices(), undefined, async request => {
      calls++;
      expect(request.stock).toBe(stock!.source.exactGlb);
      expect(request.cutters[0]!.bytes).toBe(cutter!.source.exactGlb);
      expect([...request.cutters[0]!.relativeTransform]).toEqual([1, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0]);
      return preview();
    });
    expect(calls).toBe(1);
    expect(cut).toBeDefined();
    try {
      const meshes = cut!.model.children as THREE.Mesh[];
      expect(meshes.map(mesh => mesh.material)).toEqual([stock!.mesh.material, cutter!.mesh.material]);
      expect(cut!.model.matrix.elements).toEqual(stock!.mesh.matrixWorld.elements);
      const ellipse = cut!.cutLinework?.edges[0]?.curve;
      if (ellipse?.kind !== "ellipse") throw new Error("Expected the source rim ellipse");
      const placed = new THREE.Vector3(...ellipse.center).applyMatrix4(cut!.model.matrix);
      expect(placed.toArray()).toEqual([7.5, 2, 1]);
      expect(new THREE.Vector3(...ellipse.majorAxis).length()).toBeCloseTo(fixture.sphereRim.radius, 8);
      expect(cut!.sphereCavities?.crossings?.[0]?.center).toEqual([8, 2, 1]);
    } finally { cut!.dispose?.(); }
  } finally { stock!.release(); cutter!.release(); }
});

test("discards stale poses and malformed rims and propagates worker cancellation", async () => {
  const [stock, cutter] = sources();
  try {
    const cut = (render: Parameters<typeof nativeSphereDifference>[5]) => nativeSphereDifference(stock!.source, cutter!.source, 1, new Slices(), undefined, render);
    expect(await cut(async () => ({ ...preview(), sphereRim: { ...preview().sphereRim!, radius: 0.1 } }))).toBeUndefined();
    await expect(cut(async () => { throw new Error("geometry.exact-solid-cancelled"); })).rejects.toThrow("geometry.exact-solid-cancelled");
    expect(await cut(async () => {
      cutter!.source.model.position.x += 1;
      cutter!.source.model.updateMatrixWorld(true);
      return preview();
    })).toBeUndefined();
  } finally { stock!.release(); cutter!.release(); }
});

test("captures independent preview streams and rejects malformed wire metadata", () => {
  const result = preview();
  const mutable = {
    ...result,
    labels: { faces: result.labels.faces.map(face => ({ ...face })), edges: result.labels.edges.map(edge => ({ ...edge })) },
    sphereRim: { ...result.sphereRim!, center: [...result.sphereRim!.center] as [number, number, number] },
  };
  const captured = captureSpherePreview(mutable)!;
  mutable.positions[0] = 123;
  mutable.indices[0] = 123;
  mutable.sphereRim.center[0] = 123;
  mutable.labels.faces[0]!.label = "changed";
  expect(captured.positions[0]).toBe(fixture.positions[0]!);
  expect(captured.indices[0]).toBe(fixture.indices[0]!);
  expect(captured.sphereRim!.center[0]).toBe(fixture.sphereRim.center[0]!);
  expect(captured.labels.faces[0]!.label).toBe(fixture.labels.faces[0]!.label);
  const wire = (changes: object) => ({ ...result, ...changes }) as ExactCutWorkerResult;
  expect(captureSpherePreview(wire({ sphereRim: { ...result.sphereRim, center: null } }))).toBeUndefined();
  expect(captureSpherePreview(wire({ sphereRim: { ...result.sphereRim, normal: { length: 3 } } }))).toBeUndefined();
  expect(captureSpherePreview(wire({ labels: { ...result.labels, faces: [null] } }))).toBeUndefined();
  expect(captureSpherePreview(wire({ positions: new Float32Array(1_200_003) }))).toBeUndefined();
});
