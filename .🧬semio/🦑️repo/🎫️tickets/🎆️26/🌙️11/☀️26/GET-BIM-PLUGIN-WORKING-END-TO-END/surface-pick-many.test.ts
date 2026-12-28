import { resolve } from "node:path";
import { expect, test } from "bun:test";
import { BufferGeometry, DoubleSide, Float32BufferAttribute, Mesh, MeshBasicMaterial, Plane, Ray, Raycaster, Vector3 } from "three";
const { raycastSurfaces } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📐️working-plane/🧱️surface/🟦️.ts"));
const { default: fixture } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧫️fixtures/🧱️surface-pick.json"));
import vector from "./surface-pick-many-vectors.json";

test("surface picking agrees with Three Raycaster for transformed and sectioned instances", () => {
  const data = { positions: fixture.mesh.positions, indices: fixture.mesh.indices, normals: [] };
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(data.positions, 3));
  geometry.setIndex(data.indices);
  const material = new MeshBasicMaterial({ side: DoubleSide });
  let seed = vector.seed;
  const random = () => ((seed = (1664525 * seed + 1013904223) >>> 0) / 4294967296);
  const origin = new Vector3(...vector.rayOrigin), direction = new Vector3(...vector.rayDirection);
  for (let scene = 0; scene < vector.scenes; scene++) {
    const instances = Array.from({ length: vector.instancesPerScene }, (_, i) => {
      const angle = random() * Math.PI * 2;
      return { id: String(i), meshId: "wall", position: [random()*14-7,random()*2-1,random()*5-3], rotation: [0,0,Math.sin(angle/2),Math.cos(angle/2)], scale: [(random()<0.5?-1:1)*(0.5+random()*2),0.5+random(),0.5+random()], disabled: i%19===0, provisional: i%23===0 };
    });
    const cutConstant = vector.cutConstants[scene % vector.cutConstants.length];
    const cut = cutConstant === null ? null : new Plane(new Vector3(0,0,1), cutConstant);
    const objects = instances.filter(x => !x.disabled && !x.provisional).map(x => {
      const mesh = new Mesh(geometry,material); mesh.position.fromArray(x.position); mesh.quaternion.fromArray(x.rotation); mesh.scale.fromArray(x.scale); mesh.updateMatrixWorld(); return mesh;
    });
    const expected = new Raycaster(origin,direction).intersectObjects(objects).find(x => !cut || cut.distanceToPoint(x.point)>=-1e-6)?.point;
    const actual = raycastSurfaces(new Ray(origin,direction), instances, [{id:"wall", data}], cut);
    expect(actual === null).toBe(expected === undefined);
    if (actual && expected) actual.forEach((value,i) => expect(value).toBeCloseTo(expected.toArray()[i], 5));
  }
  geometry.dispose(); material.dispose();
});
