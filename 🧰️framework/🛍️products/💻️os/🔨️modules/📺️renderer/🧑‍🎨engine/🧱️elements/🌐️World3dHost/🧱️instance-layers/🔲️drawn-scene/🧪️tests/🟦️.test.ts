import { expect, test } from "bun:test";
import { Group, Matrix4, Vector3 } from "three";
import fixture from "./🔣️.json";
import { worldDrawnScene } from "../🟦️.ts";

test("marquee uses the current individual root and retains batch-only scene records", () => {
  const parent = new Group();
  parent.position.set(...fixture.parentTranslation as [number, number, number]);
  const root = new Group();
  root.userData = { world3dInstanceRoot: true, world3dInstanceId: fixture.id };
  root.matrixAutoUpdate = false;
  root.matrix.fromArray(fixture.localMatrix);
  parent.add(root);
  const instances = [{ id: fixture.id, position: [99, 99, 99] }, { id: fixture.fallbackId }] as const;
  const meshes = [{ id: "mesh" }] as const;
  const drawn = worldDrawnScene(parent, instances, meshes);
  const expected = new Matrix4().makeTranslation(...fixture.parentTranslation as [number, number, number]).multiply(new Matrix4().fromArray(fixture.localMatrix));
  expect(drawn.instances[0]!.matrix).toEqual(expected.toArray());
  expect(new Vector3(1, 0, 0).applyMatrix4(new Matrix4().fromArray(drawn.instances[0]!.matrix!)).toArray()).toEqual([12, 22, 31]);
  expect(drawn.instances[1]).toBe(instances[1]);
  expect(drawn.meshes).toBe(meshes);
});
test("duplicate root identities cannot replace a scene pose", () => {
  const group = new Group();
  for (let i = 0; i < 2; i++) { const root = new Group(); root.userData = { world3dInstanceRoot: true, world3dInstanceId: "same" }; group.add(root); }
  const instance = { id: "same", position: [1, 2, 3] } as const;
  expect(worldDrawnScene(group, [instance], []).instances[0]).toBe(instance);
  expect(worldDrawnScene(null, [instance], []).instances[0]).toBe(instance);
});
