/** 🌲️ Picking through the instance hierarchy and over a held pose, compared with three.js's own raycasts. */
import { expect, test } from "bun:test";
import { BackSide, BoxGeometry, BufferAttribute, BufferGeometry, DoubleSide, FrontSide, GLBufferAttribute, InstancedMesh, InterleavedBuffer, InterleavedBufferAttribute, LineSegments, Points, Matrix4, Mesh, MeshBasicMaterial, Plane, Raycaster, SphereGeometry, Vector3 } from "three";
import { WorldInstancePickIndex, worldInstanceCandidates, worldInstancedRaycast, worldSurfaceRaycast } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { createWorldStaticSurfacePickerV1 } from "../../🧱️instance-layers/🧊️instance-node/👷️surface-pick-binding.ts";
import { worldSurfaceIndexV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import sectionHits from "./section-hits.json";
import progressive from "./progressive-instances.json";
import sideFixture from "./deformed-sides.json";
import { markWorldDeformed, raycastWorldDeformed, raycastWorldMorphLine, raycastWorldMorphPoints } from "../../🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts";

const grid = () => {
  const mesh = new InstancedMesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial(), 10_000);
  for (let at = 0; at < 10_000; at += 1) mesh.setMatrixAt(at, new Matrix4().makeTranslation((at % 100) * 3, Math.floor(at / 100) * 3, (at % 7) * 0.5));
  mesh.position.set(5, -2, 1);
  mesh.updateMatrixWorld(true);
  return mesh;
};

test("the instance hierarchy hits exactly what three.js hits and looks at few instances", () => {
  const mesh = grid();
  for (const [x, y, tilt] of [[5, -2, 0], [152, 148, 0.02], [302, 1, -0.3], [-50, -50, 0]] as const) {
    const ray = new Raycaster(new Vector3(x, y, 100), new Vector3(tilt, tilt / 2, -1).normalize());
    const expected: { distance: number; instanceId?: number }[] = [];
    InstancedMesh.prototype.raycast.call(mesh, ray, expected as never);
    const actual: { distance: number; instanceId?: number }[] = [];
    worldInstancedRaycast.call(mesh as never, ray as never, actual as never);
    const read = (hits: typeof actual) => hits.map((hit) => `${hit.instanceId}:${hit.distance.toFixed(6)}`).sort();
    expect(read(actual)).toEqual(read(expected));
    expect(worldInstanceCandidates(mesh as never, ray.ray as never).length).toBeLessThan(200);
  }
});

test("every published fill prefix is picked without reading instance matrices to build a hierarchy", () => {
  const mesh = new InstancedMesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial(), progressive.capacity);
  mesh.count = 0;
  const index = new WorldInstancePickIndex(mesh);
  const position = (slot: number) => [(slot % progressive.columns) * progressive.spacing, Math.floor(slot / progressive.columns) * progressive.spacing] as const;
  const ray = (x: number, y: number) => new Raycaster(new Vector3(x, y, 100), new Vector3(0, 0, -1));
  const read = (probe: Raycaster, cast: typeof mesh.raycast) => {
    const hits: Parameters<typeof mesh.raycast>[1] = [];
    cast.call(mesh, probe, hits);
    return hits.map((hit) => [hit.instanceId, hit.distance]);
  };
  const publish = (next: number, complete = next === progressive.capacity) => {
    for (let slot = mesh.count; slot < next; slot += 1) {
      const [x, y] = position(slot);
      mesh.setMatrixAt(slot, new Matrix4().makeTranslation(x, y, 0));
      index.append(slot);
    }
    mesh.count = next;
    mesh.instanceMatrix.needsUpdate = true;
    mesh.boundingSphere = null;
    index.publish(complete);
  };
  for (const prefix of progressive.visiblePrefixes) {
    publish(prefix);
    for (const slot of [0, prefix - 1, prefix]) {
      const probe = ray(...position(slot));
      const expected = read(probe, InstancedMesh.prototype.raycast);
      const matrices = mesh.instanceMatrix.array;
      let matrixReads = 0;
      mesh.instanceMatrix.array = new Proxy(matrices, {
        get(source, property) {
          if (typeof property === "string" && /^\d+$/.test(property)) matrixReads += 1;
          return Reflect.get(source, property, source);
        },
      });
      const candidates = worldInstanceCandidates(mesh, probe.ray);
      mesh.instanceMatrix.array = matrices;
      expect(matrixReads).toBe(0);
      expect(candidates.length).toBeLessThan(160);
      expect(read(probe, worldInstancedRaycast)).toEqual(expected);
    }
  }

  mesh.setMatrixAt(progressive.movedSlot, new Matrix4().makeTranslation(...progressive.movedPosition as [number, number, number]));
  mesh.instanceMatrix.needsUpdate = true;
  mesh.boundingSphere = null;
  expect(read(ray(0, 0), worldInstancedRaycast)).toEqual([]);
  expect(read(ray(500, 500), worldInstancedRaycast)).toEqual(read(ray(500, 500), InstancedMesh.prototype.raycast));

  mesh.count = 0;
  index.reset();
  publish(1, true);
  expect(read(ray(0, 0), worldInstancedRaycast)).toEqual(read(ray(0, 0), InstancedMesh.prototype.raycast));
  expect(worldInstanceCandidates(mesh, ray(500, 500).ray)).toEqual([]);
  expect(read(ray(500, 500), worldInstancedRaycast)).toEqual([]);
  mesh.dispose();
});

test("a held pose is picked at three.js's distance and a changing one at its box", () => {
  const geometry = new SphereGeometry(1, 320, 200);
  const target = geometry.attributes.position!.clone();
  for (let at = 0; at < target.count; at += 1) target.setXYZ(at, 0, 0, 1);
  geometry.morphAttributes.position = [target];
  geometry.morphTargetsRelative = true;
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: 2 }));
  mesh.morphTargetInfluences![0] = 2;
  geometry.computeBoundingBox();
  geometry.computeBoundingSphere();
  const ray = new Raycaster(new Vector3(0.2, 0.1, 10), new Vector3(0, 0, -1));
  const expected: { distance: number }[] = [];
  Mesh.prototype.raycast.call(mesh, ray, expected as never);
  const nearest = Math.min(...expected.map((hit) => hit.distance));
  markWorldDeformed(geometry as never, "clip@1");
  const held: { distance: number }[] = [];
  worldSurfaceRaycast.call(mesh as never, ray as never, held as never);
  expect(held[0]!.distance).toBeCloseTo(nearest, 4);
  markWorldDeformed(geometry as never, null);
  const moving: { distance: number }[] = [];
  worldSurfaceRaycast.call(mesh as never, ray as never, moving as never);
  expect(moving[0]!.distance).toBeCloseTo(10 - geometry.boundingBox!.max.z, 6);
});


test("deformed GPU-only positions are not read on the CPU", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new GLBufferAttribute({} as WebGLBuffer, 5126, 3, 4, 3) as unknown as Parameters<typeof geometry.setAttribute>[1]);
  const ray = new Raycaster(new Vector3(0, 0, 10), new Vector3(0, 0, -1));
  const hits: Parameters<Mesh["raycast"]>[1] = [];
  markWorldDeformed(geometry, "held");
  raycastWorldDeformed(new Mesh(geometry), ray, hits);
  raycastWorldMorphLine.call(new LineSegments(geometry), ray, hits);
  raycastWorldMorphPoints.call(new Points(geometry), ray, hits);
  expect(hits).toEqual([]);
});

for (const deformed of [false, true]) test(`${deformed ? "held deformed" : "static"} surfaces honor per-face sides like Three.js`, () => {
  const geometry = new BufferGeometry();
  const a = sideFixture.triangle;
  const b = a.map((value, i) => value + (i % 3 === 0 ? sideFixture.secondOffset : 0));
  geometry.setAttribute("position", new BufferAttribute(new Float32Array([...a, ...b]), 3));
  if (deformed) {
    geometry.morphAttributes.position = [new BufferAttribute(new Float32Array(18), 3)];
    geometry.morphTargetsRelative = true;
    markWorldDeformed(geometry, "held");
  }
  const indices = new Uint32Array(sideFixture.trianglesPerGroup * 6);
  for (let i = 0; i < sideFixture.trianglesPerGroup; i++) {
    indices.set([0, 1, 2], i * 3);
    indices.set([3, 4, 5], (i + sideFixture.trianglesPerGroup) * 3);
  }
  geometry.setIndex(new BufferAttribute(indices, 1));
  geometry.addGroup(0, sideFixture.trianglesPerGroup * 3, 0);
  geometry.addGroup(sideFixture.trianglesPerGroup * 3, sideFixture.trianglesPerGroup * 3, 1);
  const sides = { front: FrontSide, back: BackSide, double: DoubleSide };
  for (const first of sideFixture.sides) for (const second of sideFixture.sides) for (const scale of sideFixture.scalesX) {
    const materials = [new MeshBasicMaterial({ side: sides[first as keyof typeof sides] }), new MeshBasicMaterial({ side: sides[second as keyof typeof sides] })];
    const mesh = new Mesh(geometry, materials);
    mesh.scale.x = scale;
    mesh.updateMatrixWorld(true);
    for (const x of [sideFixture.rayXY[0]!, sideFixture.rayXY[0]! + sideFixture.secondOffset]) for (const z of [-sideFixture.rayHeight, sideFixture.rayHeight]) {
      const ray = new Raycaster(new Vector3(x * scale, sideFixture.rayXY[1]!, z), new Vector3(0, 0, -Math.sign(z)));
      const expected: Parameters<Mesh["raycast"]>[1] = [];
      const actual: Parameters<Mesh["raycast"]>[1] = [];
      Mesh.prototype.raycast.call(mesh, ray, expected);
      worldSurfaceRaycast.call(mesh, ray, actual);
      expect(actual.length > 0).toBe(expected.length > 0);
      if (expected.length) expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 5);
    }
    materials.forEach(material => material.dispose());
  }
  geometry.dispose();
});

test("held pose honors group changes and near clipping", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array([0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0]), 3));
  geometry.setAttribute("uv", new BufferAttribute(new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1]), 2));
  geometry.setIndex([0, 1, 2, 3, 4, 5]);
  geometry.addGroup(0, 3, 0);
  geometry.addGroup(3, 3, 1);
  const mesh = new Mesh(geometry, [new MeshBasicMaterial({ side: FrontSide }), new MeshBasicMaterial({ side: FrontSide })]);
  mesh.scale.set(2, 1, 2);
  mesh.updateMatrixWorld(true);
  markWorldDeformed(geometry, "held");
  const ray = new Raycaster(new Vector3(0.4, 0.2, 6), new Vector3(0, 0, -1), 5, 10);
  const expected: Parameters<Mesh["raycast"]>[1] = [];
  const actual: Parameters<Mesh["raycast"]>[1] = [];
  Mesh.prototype.raycast.call(mesh, ray, expected);
  raycastWorldDeformed(mesh, ray, actual);
  expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 5);
  expect(actual[0]!.uv!.x).toBeCloseTo(expected[0]!.uv!.x, 5);
  geometry.groups[1]!.materialIndex = 0;
  mesh.material[0]!.side = BackSide;
  const changed: Parameters<Mesh["raycast"]>[1] = [];
  const oracle: Parameters<Mesh["raycast"]>[1] = [];
  Mesh.prototype.raycast.call(mesh, ray, oracle);
  raycastWorldDeformed(mesh, ray, changed);
  expect(changed.length).toBe(oracle.length);
  mesh.material.forEach(material => material.dispose());
  geometry.dispose();
});

test("static hierarchy honors distance, UV and changed topology", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array([0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0]), 3));
  geometry.setAttribute("uv", new BufferAttribute(new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1]), 2));
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1]), 3));
  const count = sideFixture.trianglesPerGroup;
  const indices = new Uint32Array(count * 6);
  for (let i = 0; i < count; i++) {
    indices.set([0, 1, 2], i * 3);
    indices.set([3, 4, 5], (i + count) * 3);
  }
  geometry.setIndex(new BufferAttribute(indices, 1));
  geometry.addGroup(0, count * 3, 0);
  geometry.addGroup(count * 3, count * 3, 1);
  const materials = [new MeshBasicMaterial({ side: FrontSide }), new MeshBasicMaterial({ side: FrontSide })];
  const mesh = new Mesh(geometry, materials);
  mesh.position.set(1e12, 0, 1e12);
  mesh.scale.set(2, 1, 2);
  mesh.updateMatrixWorld(true);
  const ray = new Raycaster(new Vector3(1e12 + 0.5, 0.25, 1e12 + 6), new Vector3(0, 0, -1), 5, 10);
  const compare = () => {
    const expected: Parameters<Mesh["raycast"]>[1] = [];
    const actual: Parameters<Mesh["raycast"]>[1] = [];
    Mesh.prototype.raycast.call(mesh, ray, expected);
    worldSurfaceRaycast.call(mesh, ray, actual);
    expect(actual.length > 0).toBe(expected.length > 0);
    if (expected.length) {
      expect(actual[0]!.distance).toBeCloseTo(expected[0]!.distance, 5);
      expect(actual[0]!.uv!.x).toBeCloseTo(expected[0]!.uv!.x, 5);
      expect(actual[0]!.normal!.z).toBeCloseTo(expected[0]!.normal!.z, 5);
      expect(actual[0]!.face!.materialIndex).toBe(expected[0]!.face!.materialIndex);
    }
  };
  compare();
  geometry.groups[1]!.materialIndex = 0;
  materials[0]!.side = BackSide;
  compare();
  materials[0]!.side = FrontSide;
  geometry.setDrawRange(0, count * 3);
  compare();
  materials.forEach(material => material.dispose());
  geometry.dispose();
});

for (const interleaved of [false, true]) test(`static hierarchy follows published ${interleaved ? "interleaved" : "packed"} position and index edits`, () => {
  const { triangle, secondOffset, rayXY, rayHeight, trianglesPerGroup } = sideFixture;
  const points = [0, 2, 3, 10].flatMap(offset => triangle.map((value, i) => value + (i % 3 === 0 ? offset * secondOffset : 0)));
  const position = interleaved
    ? new InterleavedBufferAttribute(new InterleavedBuffer(new Float32Array(points.flatMap((value, i) => i % 3 === 2 ? [value, 0] : [value])), 4), 3, 0)
    : new BufferAttribute(new Float32Array(points), 3);
  const indices = new Uint32Array(trianglesPerGroup * 6);
  for (let offset = 0; offset < indices.length; offset += 3) indices.set([9, 10, 11], offset);
  indices.set([0, 1, 2]);
  const index = new BufferAttribute(indices, 1);
  const geometry = new BufferGeometry().setAttribute("position", position).setIndex(index);
  const mesh = new Mesh(geometry, new MeshBasicMaterial());
  const verify = (offset: number, found: boolean) => {
    const ray = new Raycaster(new Vector3(rayXY[0]! + offset * secondOffset, rayXY[1]!, rayHeight), new Vector3(0, 0, -1));
    const expected: Parameters<Mesh["raycast"]>[1] = [];
    const actual: Parameters<Mesh["raycast"]>[1] = [];
    Mesh.prototype.raycast.call(mesh, ray, expected);
    worldSurfaceRaycast.call(mesh, ray, actual);
    expect(expected.length > 0).toBe(found);
    expect(actual[0]?.faceIndex).toBe(expected[0]?.faceIndex);
    expect(actual[0]?.distance).toBe(expected[0]?.distance);
  };
  verify(0, true);
  for (let vertex = 0; vertex < 3; vertex++) position.setX(vertex, position.getX(vertex) + secondOffset);
  position.needsUpdate = true;
  verify(1, true);
  verify(0, false);
  for (let vertex = 0; vertex < 3; vertex++) index.setX(vertex, vertex + 3);
  index.needsUpdate = true;
  verify(2, true);
  verify(1, false);
  const replacement = index.clone();
  for (let vertex = 0; vertex < 3; vertex++) replacement.setX(vertex, vertex + 6);
  replacement.needsUpdate = true;
  geometry.setIndex(replacement);
  verify(3, true);
  verify(2, false);
  mesh.material.dispose();
  geometry.dispose();
});


test("section-clipped dense picks find the farther visible face like Three", async () => {
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(sectionHits.positions), 3));
  const indices = new Uint16Array(100_002 * 3);
  indices.set(sectionHits.head);
  for (let at = sectionHits.head.length; at < indices.length; at += 3) indices.set(sectionHits.filler, at);
  geometry.setIndex(new BufferAttribute(indices, 1));
  const plane = new Plane(new Vector3(...sectionHits.plane.slice(0, 3) as [number, number, number]), sectionHits.plane[3]);
  const material = new MeshBasicMaterial({ side: DoubleSide, clippingPlanes: [plane] });
  const mesh = new Mesh(geometry, material);
  mesh.position.fromArray(sectionHits.translation); mesh.scale.fromArray(sectionHits.scale); mesh.updateMatrixWorld(true);
  const ray = new Raycaster(new Vector3(...sectionHits.origin as [number, number, number]), new Vector3(...sectionHits.direction as [number, number, number]));
  const picker = createWorldStaticSurfacePickerV1({ register: () => () => {} }, geometry);
  picker.onSurfaceMesh(mesh);
  try {
    picker.raycast.call(mesh, ray, []);
    await worldSurfaceIndexV1(geometry, 1, () => ({ positions: geometry.attributes.position!.array, indices: geometry.index!.array })).ready();
    const oracle: Parameters<Mesh["raycast"]>[1] = [];
    Mesh.prototype.raycast.call(mesh, ray, oracle);
    oracle.sort((a, b) => a.distance - b.distance);
    expect(oracle[0]!.distance).toBe(sectionHits.unclippedDistance);
    const expected = oracle.find(hit => plane.distanceToPoint(hit.point) >= -1e-6)!;
    expect(expected.distance).toBe(sectionHits.expectedDistance);
    for (const cast of [worldSurfaceRaycast, picker.raycast]) {
      const hits: Parameters<Mesh["raycast"]>[1] = [];
      cast.call(mesh, ray, hits);
      expect(hits[0]?.distance).toBe(expected.distance);
      expect(hits[0]?.faceIndex).toBe(expected.faceIndex);
      material.clippingPlanes = null;
      const uncut: Parameters<Mesh["raycast"]>[1] = [];
      cast.call(mesh, ray, uncut);
      expect(uncut[0]?.distance).toBe(sectionHits.unclippedDistance);
      material.clippingPlanes = [plane];
    }
  } finally { picker.onSurfaceMesh(null); geometry.dispose(); material.dispose(); }
});
