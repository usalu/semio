/** 🪞️ A reflected body bakes its draw range and material groups with the reversed winding and leaves the source geometry untouched. */
import { expect, test } from "bun:test";
import * as THREE from "three";
import { bakeModel, collectPrimitives } from "../../🖋️drawing/🧊️model/🟦️.ts";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🪞️reflected-ranges/🔣️.json";

test("reflected draw ranges preserve material groups and shared attributes", async () => {
  const scene = new THREE.Scene();
  const geometry = new THREE.BufferGeometry();
  const points = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0]] as const;
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(points.flat(), 3));
  geometry.setIndex(fixture.indices);
  for (const group of fixture.groups) geometry.addGroup(group.start, group.count, group.materialIndex);
  geometry.setDrawRange(fixture.drawRange.start, fixture.drawRange.count);
  const mesh = new THREE.Mesh(geometry, [new THREE.MeshBasicMaterial(), new THREE.MeshBasicMaterial()]);
  mesh.scale.x = -1;
  scene.add(mesh);
  const model = await bakeModel(collectPrimitives(scene, new THREE.PerspectiveCamera()), new Slices());
  const reference = new THREE.BufferGeometry().copy(geometry);
  reference.setIndex(fixture.expectedIndices);
  const expected = reference.toNonIndexed().applyMatrix4(mesh.matrixWorld).getAttribute("position").array;
  expect(Array.from(model.corners, (value) => value + 0)).toEqual(Array.from(expected, (value) => value + 0));
  expect(Array.from(model.materials)).toEqual(fixture.expectedGroups.flatMap((group) => Array(group.count / 3).fill(group.materialIndex)));
  expect(Array.from(model.normals, (value) => value + 0)).toEqual([0, 0, 1, 0, 0, 1]);
  expect(geometry.getIndex()!.array).toEqual(new Uint16Array(fixture.indices));
  expect(geometry.groups).toEqual(fixture.groups);
});
