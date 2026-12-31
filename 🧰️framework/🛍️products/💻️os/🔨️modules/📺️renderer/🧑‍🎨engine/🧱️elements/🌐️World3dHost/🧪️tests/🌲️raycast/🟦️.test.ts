/** 🌲️ Picking through the instance hierarchy and over a held pose, compared with three.js's own raycasts. */
import { expect, test } from "bun:test";
import { BoxGeometry, BufferGeometry, GLBufferAttribute, InstancedMesh, LineSegments, Points, Matrix4, Mesh, MeshBasicMaterial, Raycaster, SphereGeometry, Vector3 } from "three";
import { WorldInstancePickIndex, worldInstanceCandidates, worldInstancedRaycast, worldSurfaceRaycast } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import progressive from "./progressive-instances.json";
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
