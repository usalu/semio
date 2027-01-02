import { expect, test } from "bun:test";
import { BackSide, Bone, BufferAttribute, BufferGeometry, DoubleSide, FrontSide, Mesh, MeshBasicMaterial, Raycaster, Skeleton, SkinnedMesh, Vector3 } from "three";
import { prepareWorldSurfaceSnapshotV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/👷️preparation/📏️snapshot.ts";
import { createWorldSurfacePreparationOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/👷️preparation/🟦️.ts";
import fixture from "./surface-bvh-sampling.json";

function mesh() {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions), 3));
  geometry.setIndex(new BufferAttribute(new Uint16Array(fixture.indices), 1));
  return new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
}

test("real canvas owner prepares and reuses an exact worker result", async () => {
  const source = mesh(); let pose = 0, consumer = 0, starts = 0;
  const owner = createWorldSurfacePreparationOwnerV1({ onWorkerStart: () => { starts++; } });
  const revisions = { poseRevision: () => pose, consumerRevision: () => consumer };
  const first = owner.acquire(source, revisions), second = owner.acquire(source, revisions);
  expect(starts).toBe(0);
  const changed: string[] = []; first.subscribe(() => changed.push(first.snapshot().state));
  expect(first.snapshot().state).toBe("pending");
  await Promise.all([first.prepare(), second.prepare()]);
  expect(starts).toBe(1); expect(first.snapshot().state).toBe("ready"); expect(second.snapshot().state).toBe("ready");
  const ray = new Raycaster(new Vector3(0.25, 0.25, 2), new Vector3(0,0,-1));
  const expected: Parameters<Mesh["raycast"]>[1] = [], actual: Parameters<Mesh["raycast"]>[1] = [];
  source.raycast(ray, expected); expect(first.raycast(ray, actual)).toBe(true);
  expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 6); expect(actual[0]!.faceIndex).toBe(expected[0]!.faceIndex); expect(actual[0]!.object).toBe(source);
  first.release(); expect(second.snapshot().state).toBe("ready");
  second.invalidate(); expect(second.snapshot().state).toBe("pending");
  pose++; expect(second.raycast(ray, [])).toBe(false); await second.prepare(); expect(second.snapshot().state).toBe("ready");
  expect(starts).toBe(2); expect(changed).toContain("ready");
  owner.dispose(); expect(second.snapshot().state).toBe("disposed");
  source.geometry.dispose(); source.material.dispose();
});

test("unsupported and disposed geometry terminate with an explicit state", async () => {
  const source = mesh(); const owner = createWorldSurfacePreparationOwnerV1({ maximumBytes: 1 });
  const lease = owner.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
  await lease.prepare(); expect(lease.snapshot().state).toBe("failed");
  source.geometry.dispose(); expect(lease.snapshot().state).toBe("disposed"); owner.dispose(); source.material.dispose();
});

test("in-flight invalidation retries the latest revision and rebinds replacement geometry", async () => {
  const source = mesh(); let pose = 0, starts = 0;
  const owner = createWorldSurfacePreparationOwnerV1({ chunk: 1, onWorkerStart: () => { starts++; } });
  const lease = owner.acquire(source, { poseRevision: () => pose, consumerRevision: () => 0 });
  const first = lease.prepare(); lease.invalidate(); pose++;
  const second = lease.prepare(); await Promise.all([first, second]);
  expect(lease.snapshot().state).toBe("ready"); expect(starts).toBe(1);
  const old = source.geometry, replacement = mesh().geometry;
  lease.invalidate(); source.geometry = replacement; await lease.prepare();
  expect(lease.snapshot().state).toBe("ready"); old.dispose(); expect(lease.snapshot().state).toBe("ready");
  replacement.dispose(); expect(lease.snapshot().state).toBe("disposed");
  owner.dispose(); source.material.dispose();
});

test("subscriptions are independently retired even for the same callback", async () => {
  const source = mesh(), owner = createWorldSurfacePreparationOwnerV1();
  const revisions = { poseRevision: () => 0, consumerRevision: () => 0 };
  const first = owner.acquire(source, revisions), second = owner.acquire(source, revisions);
  let calls = 0; const listener = () => { calls++; };
  first.subscribe(listener); second.subscribe(listener); first.release();
  await second.prepare(); expect(calls).toBeGreaterThan(0);
  second.release(); owner.dispose(); source.geometry.dispose(); source.material.dispose();
});

test("worker hit shape and group sides match Three across a mirrored instance", async () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array([0,0,1,1,0,1,0,1,1,0,0,0,1,0,0,0,1,0]), 3));
  geometry.setAttribute("uv", new BufferAttribute(new Float32Array([0,0,1,0,0,1,0,0,1,0,0,1]), 2));
  geometry.setAttribute("uv1", new BufferAttribute(new Float32Array([0,0,1,0,0,1,0,0,1,0,0,1]), 2));
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array([0,0,1,0,0,1,0,0,1,0,0,1,0,0,1,0,0,1]), 3));
  geometry.setIndex([0,1,2,3,4,5]); geometry.addGroup(0,3,0); geometry.addGroup(3,3,1);
  const materials = [new MeshBasicMaterial(), new MeshBasicMaterial()];
  const source = new Mesh(geometry, materials); source.position.set(1e8,0,0); source.scale.set(-2,1,2); source.updateMatrixWorld(true);
  const owner = createWorldSurfacePreparationOwnerV1();
  const lease = owner.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 }); await lease.prepare();
  expect(lease.snapshot().state).toBe("ready");
  for (const front of [FrontSide, BackSide, DoubleSide]) for (const back of [FrontSide, BackSide, DoubleSide]) for (const z of [-5,5]) for (const near of [0,4]) {
    materials[0]!.side = front; materials[1]!.side = back;
    const ray = new Raycaster(new Vector3(1e8 - 0.5, 0.25, z), new Vector3(0,0,-Math.sign(z)), near, 20);
    const expected: Parameters<Mesh["raycast"]>[1] = [], actual: Parameters<Mesh["raycast"]>[1] = [];
    source.raycast(ray, expected); expected.sort((a,b) => a.distance - b.distance); expect(lease.raycast(ray, actual)).toBe(true);
    expect(actual.length > 0).toBe(expected.length > 0);
    if (expected.length) {
      expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 6);
      expect(actual[0]!.faceIndex).toBe(expected[0]!.faceIndex);
      expect(actual[0]!.face!.materialIndex).toBe(expected[0]!.face!.materialIndex);
      expect(actual[0]!.uv!.x).toBeCloseTo(expected[0]!.uv!.x, 6);
      expect(actual[0]!.uv1!.y).toBeCloseTo(expected[0]!.uv1!.y, 6);
      expect(actual[0]!.normal!.z).toBeCloseTo(expected[0]!.normal!.z, 6);
      expect(actual[0]!.object).toBe(source);
    }
  }
  lease.release(); owner.dispose(); geometry.dispose(); materials.forEach(material => material.dispose());
});

test("held skinned pose is prepared through the actual vertex sampler", async () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions), 3));
  geometry.setAttribute("skinIndex", new BufferAttribute(new Uint16Array([0,0,0,0, 0,0,0,0, 0,0,0,0]), 4));
  geometry.setAttribute("skinWeight", new BufferAttribute(new Float32Array([1,0,0,0, 1,0,0,0, 1,0,0,0]), 4));
  const source = new SkinnedMesh(geometry, new MeshBasicMaterial({ side: DoubleSide })), bone = new Bone();
  source.add(bone); source.bind(new Skeleton([bone])); bone.position.x = 1; source.updateMatrixWorld(true); source.skeleton.update();
  let revision = 0;
  const owner = createWorldSurfacePreparationOwnerV1(), lease = owner.acquire(source, { poseRevision: () => revision, consumerRevision: () => 0 });
  await lease.prepare(); expect(lease.snapshot().state).toBe("ready");
  const ray = new Raycaster(new Vector3(1.25, 0.25, 2), new Vector3(0,0,-1));
  const expected: Parameters<Mesh["raycast"]>[1] = [], actual: Parameters<Mesh["raycast"]>[1] = [];
  source.raycast(ray, expected); expect(lease.raycast(ray, actual)).toBe(true);
  expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 6); expect(actual[0]!.object).toBe(source);
  lease.invalidate(); bone.position.x = 2; revision++; source.updateMatrixWorld(true); source.skeleton.update();
  expect(lease.snapshot().state).toBe("pending"); await lease.prepare();
  expect(lease.raycast(ray, [])).toBe(true);
  const shifted: Parameters<Mesh["raycast"]>[1] = []; lease.raycast(new Raycaster(new Vector3(2.25,0.25,2), new Vector3(0,0,-1)), shifted); expect(shifted).toHaveLength(1);
  lease.release(); owner.dispose(); geometry.dispose(); source.material.dispose();
});

test("busy admission fails explicitly and can retry after the first job", async () => {
  const firstMesh = mesh(), secondMesh = mesh(), owner = createWorldSurfacePreparationOwnerV1({ chunk: 1 });
  const revisions = { poseRevision: () => 0, consumerRevision: () => 0 };
  const first = owner.acquire(firstMesh, revisions), second = owner.acquire(secondMesh, revisions);
  const running = first.prepare(); await second.prepare(); expect(second.snapshot().state).toBe("failed");
  await running; expect(first.snapshot().state).toBe("ready"); await second.prepare(); expect(second.snapshot().state).toBe("ready");
  first.release(); second.release(); owner.dispose(); firstMesh.geometry.dispose(); secondMesh.geometry.dispose(); firstMesh.material.dispose(); secondMesh.material.dispose();
});

test("timeout, worker failure and owner disposal never leave pending work", async () => {
  const source = mesh();
  const timed = createWorldSurfacePreparationOwnerV1({ chunk: 1, timeoutMs: 1 });
  const timeLease = timed.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
  await timeLease.prepare(); expect(timeLease.snapshot().state).toBe("failed"); timed.dispose();
  const failed = createWorldSurfacePreparationOwnerV1({ onWorkerStart: () => { throw new Error("worker failure"); } });
  const failureLease = failed.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
  await failureLease.prepare(); expect(failureLease.snapshot().state).toBe("failed"); failed.dispose();
  const retiring = createWorldSurfacePreparationOwnerV1({ chunk: 1 });
  const retired = retiring.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
  const pending = retired.prepare(); retiring.dispose(); await pending; expect(retired.snapshot().state).toBe("disposed");
  source.geometry.dispose(); source.material.dispose();
});

test("source revision is revalidated before the next query", async () => {
  const source = mesh(), owner = createWorldSurfacePreparationOwnerV1();
  const lease = owner.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 }); await lease.prepare();
  source.geometry.getAttribute("position").needsUpdate = true;
  expect(lease.snapshot().state).toBe("pending");
  expect(lease.raycast(new Raycaster(), [])).toBe(false);
  lease.release(); owner.dispose(); source.geometry.dispose(); source.material.dispose();
});

test("packed positions copy in bounded slices and custom accessors sample through Three", async () => {
  for (const custom of [false, true]) {
    const source = mesh(), attribute = source.geometry.getAttribute("position") as BufferAttribute, array = attribute.array as Float32Array;
    let copies = 0, reads = 0; const subarray = Float32Array.prototype.subarray;
    Float32Array.prototype.subarray = function(start, end) { if (this === array) copies++; return subarray.call(this, start, end); };
    if (custom) { const getX = attribute.getX.bind(attribute); attribute.getX = i => { reads++; return getX(i) + 1; }; }
    const owner = createWorldSurfacePreparationOwnerV1({ chunk: 1 });
    const lease = owner.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
    try { await lease.prepare(); } finally { Float32Array.prototype.subarray = subarray; }
    expect(lease.snapshot().state).toBe("ready");
    expect(custom ? reads : copies).toBeGreaterThan(0);
    const ray = new Raycaster(new Vector3(custom ? 1.25 : 0.25, 0.25, 2), new Vector3(0,0,-1));
    const expected: Parameters<Mesh["raycast"]>[1] = [], actual: Parameters<Mesh["raycast"]>[1] = [];
    source.raycast(ray, expected); expect(lease.raycast(ray, actual)).toBe(true);
    expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 6);
    lease.release(); owner.dispose(); source.geometry.dispose(); source.material.dispose();
  }
});

test("custom sampler and active morph use posed Three vertices", async () => {
  for (const mode of ["custom", "morph"] as const) {
    const source = mesh();
    if (mode === "custom") { const sample = source.getVertexPosition.bind(source); source.getVertexPosition = (i, target) => { sample(i, target); target.z += 1; return target; }; }
    else { source.geometry.morphAttributes.position = [new BufferAttribute(new Float32Array(fixture.positions.map((v, i) => i % 3 === 2 ? v + 1 : v)), 3)]; source.updateMorphTargets(); source.morphTargetInfluences![0] = 1; }
    const owner = createWorldSurfacePreparationOwnerV1({ chunk: 1 }), lease = owner.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
    await lease.prepare(); expect(lease.snapshot().state).toBe("ready");
    const ray = new Raycaster(new Vector3(0.25, 0.25, 3), new Vector3(0,0,-1));
    const expected: Parameters<Mesh["raycast"]>[1] = [], actual: Parameters<Mesh["raycast"]>[1] = [];
    source.raycast(ray, expected); expect(lease.raycast(ray, actual)).toBe(true);
    expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 6);
    lease.release(); owner.dispose(); source.geometry.dispose(); source.material.dispose();
  }
});

test("packed eligibility changes during a yield reject the old snapshot", async () => {
  const source = mesh();
  await expect(prepareWorldSurfaceSnapshotV1(source, { signal: new AbortController().signal, chunk: 1, maximumBytes: 100000, poseRevision: () => 0, consumerRevision: () => 0, yieldStep: async () => { const sample = source.getVertexPosition.bind(source); source.getVertexPosition = (i, target) => sample(i, target); } })).rejects.toThrow("stale geometry or owner");
  source.geometry.dispose(); source.material.dispose();
});

test("a position buffer with a custom view constructor stays on the native sampler", async () => {
  const source = mesh();
  const positions = source.geometry.getAttribute("position").array as Float32Array;
  Object.defineProperty(positions, "constructor", {
    value: { [Symbol.species]: function unexpectedView() { throw new Error("Custom position views are not required for sampling"); } },
    configurable: true,
  });
  const owner = createWorldSurfacePreparationOwnerV1({ chunk: 1 });
  const lease = owner.acquire(source, { poseRevision: () => 0, consumerRevision: () => 0 });
  try {
    await lease.prepare();
    expect(lease.snapshot().state).toBe("ready");
    const ray = new Raycaster(new Vector3(0.25, 0.25, 2), new Vector3(0, 0, -1));
    const direct: Parameters<Mesh["raycast"]>[1] = [], prepared: Parameters<Mesh["raycast"]>[1] = [];
    source.raycast(ray, direct);
    expect(lease.raycast(ray, prepared)).toBe(true);
    expect(prepared[0]?.faceIndex).toBe(direct[0]?.faceIndex);
    expect(prepared[0]?.distance).toBeCloseTo(direct[0]!.distance, 8);
  } finally {
    lease.release();
    owner.dispose();
    source.geometry.dispose();
    source.material.dispose();
  }
});
