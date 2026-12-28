/** 🧊️ Selection fit follows the live pose and the actual deformed mesh bounds. */
import { expect, test } from "bun:test";
import { Box3, BoxGeometry, Group, Mesh, MeshBasicMaterial } from "three";
import { worldDrawnScene } from "../../🧱️instance-layers/🔲️drawn-scene/🟦️.ts";
import { worldFitBoundsV1 } from "../../🔍️view-fit/🟦️.ts";

test("the fit uses the moved and deformed object drawn by Three.js", () => {
  const group = new Group(), root = new Group();
  root.userData = { world3dInstanceRoot: true, world3dInstanceId: "part", world3dPosed: "deformed" };
  root.position.set(7, 3, -2);
  root.add(new Mesh(new BoxGeometry(2, 4, 6), new MeshBasicMaterial()));
  group.add(root);
  group.userData.world3dPosedRoots = new Set([root]);
  const scene = worldDrawnScene(group as never, [{ id: "part", meshId: "original" }], []);
  const bounds = worldFitBoundsV1(scene.instances, scene.meshes, null)!;
  const box = new Box3().setFromObject(root);
  bounds.flat().forEach((value, index) => expect(value).toBeCloseTo([...box.min.toArray(), ...box.max.toArray()][index]!, 9));
});
