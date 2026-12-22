import { expect, test } from "bun:test";
import * as THREE from "three";
import { prepareIconSvgMeshes } from "../../🖋️drawing/🟦️.ts";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🪞️reflected-ranges/🔣️.json";

test("reflected draw ranges preserve material groups and shared attributes", async () => {
  const scene = new THREE.Scene();
  const geometry = new THREE.BufferGeometry();
  const position = new THREE.Float32BufferAttribute([0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0], 3);
  geometry.setAttribute("position", position);
  geometry.setIndex(fixture.indices);
  for (const group of fixture.groups) geometry.addGroup(group.start, group.count, group.materialIndex);
  geometry.setDrawRange(fixture.drawRange.start, fixture.drawRange.count);
  const mesh = new THREE.Mesh(geometry, [new THREE.MeshBasicMaterial(), new THREE.MeshBasicMaterial()]);
  mesh.scale.x = -1;
  scene.add(mesh);
  const owned = await prepareIconSvgMeshes(scene);
  try {
    expect(Array.from(mesh.geometry.getIndex()!.array)).toEqual(fixture.expectedIndices);
    expect(mesh.geometry.groups).toEqual(fixture.expectedGroups);
    expect(mesh.geometry.getAttribute("position")).toBe(position);
    expect(geometry.getIndex()!.array).toEqual(new Uint16Array(fixture.indices));
  } finally {
    for (const item of owned) item.dispose();
  }
});
