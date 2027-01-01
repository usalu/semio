/** 🧲️ Marker manipulation: the surface hit, the drag preview, the picked markers' gumball preview and fit bounds, checked against three's raycaster, matrices and boxes. */
import { expect, test } from "bun:test";
import { Box3, BoxGeometry, BufferAttribute, BufferGeometry, DoubleSide, Group, Mesh, MeshBasicMaterial, Plane, Quaternion, Ray, Raycaster, Vector3 } from "three";
import { worldMarkerDropArgsV1, worldMarkerFreePointV1, worldMarkerSurfaceHitV1, worldMarkersWithSurfaceDragV1 } from "../../🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts";
import { worldVorticesWithGumballPreview } from "../../🧮️gumball-math/🟦️.ts";
import { worldMarkerFitBoundsV1 } from "../../🔍️view-fit/🟦️.ts";
import fixture from "../../🧫️fixtures/🧲️surface-drag.json";

const close = (actual: readonly number[], expected: readonly number[]) => expected.forEach((value, at) => expect(actual[at]).toBeCloseTo(value, 9));

for (const row of fixture.rays) test(row.name, async () => {
  const instance = fixture.instances[0]!;
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(fixture.meshes[0]!.data.positions), 3)).setIndex(fixture.meshes[0]!.data.indices);
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  const root = new Group(), scene = new Group();
  root.userData = { world3dInstanceRoot: true, world3dInstanceId: instance.id };
  root.position.fromArray(instance.position);
  root.quaternion.fromArray(instance.rotation as [number, number, number, number]);
  root.scale.fromArray(instance.scale);
  const handle = new Mesh(new BoxGeometry(100, 1, 100), new MeshBasicMaterial());
  handle.position.set(0, -3, 0);
  root.add(mesh);
  scene.add(root, handle);
  scene.updateMatrixWorld(true);
  const origin = new Vector3(...row.origin), direction = new Vector3(...row.direction);
  const oracle = new Raycaster(origin, direction).intersectObject(mesh)[0];
  const owner = new AbortController();
  const cancelled = worldMarkerSurfaceHitV1(scene, { origin, direction }, null, owner.signal).ready();
  owner.abort();
  expect(await cancelled).toEqual([null]);
  const first = worldMarkerSurfaceHitV1(scene, { origin, direction }, null);
  expect(first.share).toBe(0);
  await first.ready();
  const { hit, share } = worldMarkerSurfaceHitV1(scene, { origin, direction }, null);
  expect(share).toBe(1);
  if (row.objectId === null) return expect([hit, oracle]).toEqual([null, undefined]);
  close(hit!.position, oracle!.point.toArray());
  const normal = oracle!.face!.normal.clone().transformDirection(mesh.matrixWorld);
  if (normal.dot(direction) > 0) normal.negate();
  close(hit!.normal, normal.toArray());
  expect(hit!.objectId).toBe(row.objectId);
});

test("an unindexed surface leaves the marker on the viewer's plane under the pointer", () => {
  const origin = new Vector3(1, -4, 2), direction = new Vector3(0.1, 1, 0.2).normalize(), forward = new Vector3(0, 1, 0);
  const point = worldMarkerFreePointV1([0, 3, 0], { origin, direction }, forward)!;
  close(point, new Ray(origin, direction).intersectPlane(new Plane().setFromNormalAndCoplanarPoint(forward, new Vector3(0, 3, 0)), new Vector3())!.toArray());
});

test("every copy of the dragged marker follows by the same step and faces the hit normal", () => {
  const marker = fixture.markers[0]! as never as Parameters<typeof worldMarkerDropArgsV1>[0]["marker"];
  const hit = { position: [1, 2, 3] as const, normal: [0, -1, 0] as const, objectId: "part" };
  const shown = worldMarkersWithSurfaceDragV1(fixture.markers as never, { marker, hit });
  close(shown[0]!.position, [1, 2, 3]);
  close(shown[1]!.position, [9, 2, 3]);
  expect(shown[1]!.direction).toEqual([0, -1, 0]);
  expect(shown[2]).toBe(fixture.markers[2] as never);
  expect(worldMarkerDropArgsV1({ marker, hit }, "w1")).toEqual({ id: "vortex:v1", position: [1, 2, 3], normal: [0, -1, 0], objectId: "part", windowId: "w1" });
});

for (const row of fixture.rotations) test(row.name, () => {
  const turn = new Quaternion().setFromAxisAngle(new Vector3(...row.axis), row.angle);
  const pose = { position: [1, 0, 0] as [number, number, number], quaternion: [0, 0, 0, 1] as [number, number, number, number], scale: [1, 1, 1] as [number, number, number] };
  const after = { ...pose, quaternion: turn.toArray() as [number, number, number, number] };
  const preview = { sourceId: "w", transformMode: "transform", handleKind: "rotateZ", before: pose, after, instanceIds: row.selected, pivot: pose.position, useSelectionPivot: false };
  const shown = worldVorticesWithGumballPreview(fixture.markers as never, preview as never, new Map());
  for (const object of ["a", "b"]) {
    const picked = fixture.markers.filter((marker) => marker.objectId === object && row.selected.includes(marker.interactionId));
    const centre = picked.reduce((sum, marker) => sum.add(new Vector3(...marker.position)), new Vector3()).divideScalar(picked.length);
    for (const marker of picked) {
      const moved = shown.find((entry) => entry.fullId === marker.fullId)!;
      close(moved.position, new Vector3(...marker.position).sub(centre).applyQuaternion(turn).add(centre).toArray());
      close(moved.direction!, new Vector3(...marker.direction).applyQuaternion(turn).toArray());
    }
  }
});

for (const row of fixture.fits) test(row.name, () => {
  const box = new Box3();
  if (row.bounds) box.set(new Vector3(...row.bounds[0]!), new Vector3(...row.bounds[1]!));
  for (const marker of fixture.markers) {
    if (!row.ids.includes(marker.fullId) && !row.ids.includes(marker.interactionId)) continue;
    const centre = new Vector3(...marker.position);
    box.union(new Box3(centre.clone().subScalar(marker.radius), centre.clone().addScalar(marker.radius)));
  }
  const actual = worldMarkerFitBoundsV1(fixture.markers as never, new Set(row.ids), row.bounds as never);
  if (box.isEmpty()) return expect(actual).toBeNull();
  close(actual!.flat(), [...box.min.toArray(), ...box.max.toArray()]);
});

test("marker movement hits a surface placed far from world origin", async () => {
  const shape = fixture.meshes[0]!.data;
  const row = fixture.largeTranslation;
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(shape.positions), 3)).setIndex(shape.indices);
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  const root = new Group();
  root.userData = { world3dInstanceRoot: true, world3dInstanceId: row.objectId };
  root.position.fromArray(row.position);
  root.add(mesh);
  root.updateMatrixWorld(true);
  const ray = new Raycaster(new Vector3(...row.origin), new Vector3(...row.direction));
  const oracle = ray.intersectObject(mesh)[0];
  expect(oracle!.distance).toBe(row.distance);
  await worldMarkerSurfaceHitV1(root, ray.ray, null).ready();
  const actual = worldMarkerSurfaceHitV1(root, ray.ray, null).hit;
  expect(actual?.objectId).toBe(row.objectId);
  close(actual!.position, oracle!.point.toArray());
  close(actual!.normal, [0, 0, 1]);
  mesh.material.dispose();
  geometry.dispose();
});
