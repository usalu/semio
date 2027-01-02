import { expect, test } from "bun:test";
import { Bone, BufferAttribute, BufferGeometry, DoubleSide, Float32BufferAttribute, InterleavedBuffer, InterleavedBufferAttribute, Mesh, MeshBasicMaterial, Raycaster, Skeleton, SkinnedMesh, Vector3 } from "three";
import fixture from "./surface-bvh-sampling.json";
import { prepareSampledSurfaceBvh } from "./surface-bvh-sampling.ts";

function sample(skinned: boolean, indexed: boolean) {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.positions, 3));
  const uvNormal = new InterleavedBuffer(new Float32Array(fixture.uvNormal), 5);
  geometry.setAttribute("uv", new InterleavedBufferAttribute(uvNormal, 2, 0));
  geometry.setAttribute("normal", new InterleavedBufferAttribute(uvNormal, 3, 2));
  geometry.setAttribute("uv1", new InterleavedBufferAttribute(uvNormal, 2, 0));
  if (indexed) geometry.setIndex(new BufferAttribute(new Uint16Array(fixture.indices), 1));
  geometry.addGroup(0, 3, 0);
  geometry.setDrawRange(0, 3);
  const material = new MeshBasicMaterial({ side: DoubleSide });
  if (!skinned) return { mesh: new Mesh(geometry, material), bone: null };
  const influences = new InterleavedBuffer(new Float32Array(fixture.influences), 8);
  geometry.setAttribute("skinIndex", new InterleavedBufferAttribute(influences, 4, 0));
  geometry.setAttribute("skinWeight", new InterleavedBufferAttribute(influences, 4, 4));
  const mesh = new SkinnedMesh(geometry, material), bone = new Bone();
  mesh.add(bone); mesh.bind(new Skeleton([bone])); bone.position.x = fixture.skinShift; mesh.updateMatrixWorld(true); mesh.skeleton.update();
  return { mesh, bone };
}

for (const skinned of [false, true]) for (const indexed of [false, true]) test(`sampled ${skinned ? "skin" : "mesh"} ${indexed ? "indexed" : "nonindexed"} matches Three`, async () => {
  const { mesh } = sample(skinned, indexed);
  let yields = 0;
  const index = await prepareSampledSurfaceBvh(mesh, { signal: new AbortController().signal, chunk: 1, maximumBytes: 1024, poseRevision: () => 1, consumerRevision: () => 1, yieldStep: async () => { yields++; } });
  expect(yields).toBeGreaterThan(0);
  const ray = new Raycaster(new Vector3(skinned ? 1.25 : 0.25, 0.25, 2), new Vector3(0,0,-1));
  const expected: Parameters<Mesh["raycast"]>[1] = []; mesh.raycast(ray, expected);
  const hit = index.cast({ origin: ray.ray.origin.toArray(), direction: ray.ray.direction.toArray(), sides: [DoubleSide], near: 0, far: 10 });
  expect(hit!.distance).toBeCloseTo(expected[0]!.distance, 5);
  expect(hit!.uv![0]).toBeCloseTo(expected[0]!.uv!.x, 5);
  expect(hit!.normal![2]).toBeCloseTo(expected[0]!.normal!.z, 5);
  expect(hit!.uv1![0]).toBeCloseTo(expected[0]!.uv1!.x, 5);
  expect(hit!.face!.a).toBe(expected[0]!.face!.a);
  expect(hit!.point[0]).toBeCloseTo(expected[0]!.point.x, 5);
  index.dispose(); mesh.geometry.dispose(); mesh.material.dispose();
});

test("sampling refuses cancellation and stale pose, consumer or source at each yield", async () => {
  for (const mode of ["abort", "pose", "consumer", "topology", "source", "interleaved", "index"]) {
    const { mesh } = sample(true, true), abort = new AbortController();
    let pose = 0, consumer = 0, calls = 0;
    const result = prepareSampledSurfaceBvh(mesh, { signal: abort.signal, chunk: 1, maximumBytes: 1024, poseRevision: () => pose, consumerRevision: () => consumer, yieldStep: async () => {
      calls++; if (mode === "abort") abort.abort(); if (mode === "pose") pose++; if (mode === "consumer") consumer++; if (mode === "topology") mesh.geometry.setDrawRange(0, 0); if (mode === "source") mesh.geometry.getAttribute("position").needsUpdate = true; if (mode === "interleaved") (mesh.geometry.getAttribute("skinWeight") as InterleavedBufferAttribute).data.needsUpdate = true; if (mode === "index") mesh.geometry.getIndex()!.needsUpdate = true;
    } });
    await expect(result).rejects.toThrow(); expect(calls).toBe(1);
    mesh.geometry.dispose(); mesh.material.dispose();
  }
});

test("sampling enforces a byte budget before yielding", async () => {
  const { mesh } = sample(false, false); let calls = 0;
  await expect(prepareSampledSurfaceBvh(mesh, { signal: new AbortController().signal, chunk: 1, maximumBytes: 1, poseRevision: () => 0, consumerRevision: () => 0, yieldStep: async () => { calls++; } })).rejects.toThrow();
  expect(calls).toBe(0); mesh.geometry.dispose(); mesh.material.dispose();
});

test("publication and later use reject a replaced owner or disposed index", async () => {
  const { mesh } = sample(true, true);
  let pose = 0;
  const base = { signal: new AbortController().signal, chunk: 3, maximumBytes: 1024, poseRevision: () => pose, consumerRevision: () => 0, yieldStep: async () => {} };
  const stale = prepareSampledSurfaceBvh(mesh, { ...base, workerFactory: () => { pose++; return new Worker(new URL("./surface-bvh-proof.worker.ts", import.meta.url), { type: "module" }); } });
  await expect(stale).rejects.toThrow("stale");
  const index = await prepareSampledSurfaceBvh(mesh, base);
  const query = { origin: [1.25, 0.25, 2] as const, direction: [0, 0, -1] as const, sides: [DoubleSide], near: 0, far: 10 };
  expect(index.cast(query)).not.toBeNull();
  pose++; expect(() => index.cast(query)).toThrow("stale");
  index.dispose(); expect(() => index.cast(query)).toThrow("retired");
  mesh.geometry.dispose(); mesh.material.dispose();
});

test("held morph samples actual Mesh positions and rejects changed morph attributes", async () => {
  const { mesh } = sample(false, true);
  mesh.geometry.morphAttributes.position = [new Float32BufferAttribute(fixture.morph, 3)];
  mesh.geometry.morphTargetsRelative = true;
  mesh.updateMorphTargets(); mesh.morphTargetInfluences![0] = fixture.morphWeight;
  let pose = 0;
  const options = { signal: new AbortController().signal, chunk: 1, maximumBytes: 1024, poseRevision: () => pose, consumerRevision: () => 0, yieldStep: async () => {} };
  const index = await prepareSampledSurfaceBvh(mesh, options);
  const ray = new Raycaster(new Vector3(0.75, 0.25, 2), new Vector3(0,0,-1));
  const expected: Parameters<Mesh["raycast"]>[1] = []; mesh.raycast(ray, expected);
  const hit = index.cast({ origin: ray.ray.origin.toArray(), direction: ray.ray.direction.toArray(), sides: [DoubleSide], near: 0, far: 10 });
  expect(hit!.distance).toBeCloseTo(expected[0]!.distance, 5);
  expect(hit!.uv![0]).toBeCloseTo(expected[0]!.uv!.x, 5);
  mesh.geometry.morphAttributes.position[0]!.needsUpdate = true;
  expect(() => index.cast({ origin: [0.75, 0.25, 2], direction: [0,0,-1], sides: [DoubleSide], near: 0, far: 10 })).toThrow("stale");
  index.dispose(); mesh.geometry.dispose(); mesh.material.dispose();
});
