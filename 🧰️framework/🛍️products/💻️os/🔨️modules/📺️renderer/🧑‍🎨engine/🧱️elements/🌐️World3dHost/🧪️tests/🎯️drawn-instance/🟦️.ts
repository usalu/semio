/** 🎯️ A press on a building whose parts share one origin means the part drawn under the pointer; three's own raycaster is the independent judge. */
import { expect, it } from "vitest";
import * as THREE from "three";
import provisionalCases from "./provisional.json";
import { drawnInstanceIdAt, resolveClickInstanceId } from "../../🎯️marquee-and-bridges/🟦️.tsx";

const quad = (id: string, corners: readonly (readonly number[])[]) => ({ id, data: { positions: corners.flat(), normals: [], indices: [0, 1, 2, 0, 2, 3] } });
const meshes = [
  quad("south", [[0, 0, 0], [8, 0, 0], [8, 0, 2.7], [0, 0, 2.7]]),
  quad("east", [[8, 0, 0], [8, 6, 0], [8, 6, 2.7], [8, 0, 2.7]]),
  quad("roof", [[0, 0, 2.7], [8, 0, 2.7], [8, 6, 2.7], [0, 6, 2.7]]),
  quad("floor", [[0, 0, 0], [0, 6, 0], [8, 6, 0], [8, 0, 0]]),
] as never;
const instances = [...["south", "east", "roof", "floor"].map((id) => ({ id, meshId: id, position: [0, 0, 0] })), { id: "zone", meshId: "roof", position: [0, 0, 0], disabled: true }] as never;
const rect = { left: 0, top: 0, width: 880, height: 942 } as DOMRect;
const camera = new THREE.PerspectiveCamera(50, 880 / 942, 0.1, 1000);
camera.up.set(0, 0, 1);
camera.position.set(15.2, -8.2, 9.76);
camera.lookAt(4, 3, 1.35);
camera.updateMatrixWorld(true);
camera.updateProjectionMatrix();

const judge = (x: number, y: number): string | null => {
  const scene = (meshes as unknown as ReturnType<typeof quad>[]).map((mesh) => {
    const geometry = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(mesh.data.positions, 3)).setIndex(mesh.data.indices);
    const object = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ side: THREE.DoubleSide }));
    object.name = mesh.id;
    return object;
  });
  const caster = new THREE.Raycaster();
  caster.setFromCamera(new THREE.Vector2((x / rect.width) * 2 - 1, -((y / rect.height) * 2 - 1)), camera);
  return caster.intersectObjects(scene)[0]?.object.name ?? null;
};

it("agrees with three's raycaster all over the window", () => {
  const met = new Set<string | null>();
  for (let x = 10; x < rect.width; x += 35) {
    for (let y = 10; y < rect.height; y += 35) {
      const expected = judge(x, y);
      met.add(expected);
      expect([x, y, drawnInstanceIdAt(instances, meshes, { x, y }, rect, camera as never)]).toEqual([x, y, expected]);
      if (expected !== null) expect(resolveClickInstanceId(instances, meshes, { x, y }, rect, camera as never)).toBe(expected);
    }
  }
  expect([...met].sort()).toEqual([null, "east", "roof", "south"].sort());
});

it.each(provisionalCases)("$name preserves pick ownership", ({ instances, expected }) => {
  const view = new THREE.PerspectiveCamera(45, 1, 0.1, 100); view.position.set(0, 0, 10); view.lookAt(0, 0, 0); view.updateMatrixWorld(true);
  const face = quad("face", [[-1,-1,0],[1,-1,0],[1,1,0],[-1,1,0]]);
  const bounds = { left: 0, top: 0, width: 800, height: 800 } as DOMRect;
  const actual = resolveClickInstanceId(instances as never, [face] as never, { x: 400, y: 400 }, bounds, view as never);
  expect(actual).toBe(expected);
  if (expected === "real") {
    const geometry = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(face.data.positions, 3)).setIndex(face.data.indices);
    const ray = new THREE.Raycaster(); ray.setFromCamera(new THREE.Vector2(0, 0), view);
    expect(ray.intersectObject(new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ side: THREE.DoubleSide }))).length).toBeGreaterThan(0);
    geometry.dispose();
  }
});
