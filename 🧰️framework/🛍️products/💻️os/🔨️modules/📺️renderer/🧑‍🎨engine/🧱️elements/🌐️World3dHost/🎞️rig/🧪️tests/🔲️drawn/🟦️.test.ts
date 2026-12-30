/** 🔲️ Animated instances and the drawn scene, its box compared with three.js's own. */
import { expect, test } from "bun:test";
import { Box3, BoxGeometry, Group, Mesh, MeshBasicMaterial, Vector3 } from "three";
import { worldFitBoundsV1 } from "../../../🔍️view-fit/🟦️.ts";
import { rigAnimatedInstances, worldDrawnScene } from "../../🔲️drawn/🟦️.ts";
import { readRigLane } from "../../🧬️lane/🟦️.ts";
import { laneOf } from "../🧰️build.ts";
import fixture from "../../🧫️fixtures/🎞️rig.json";

const records = [0, 1, 2, 3].map((node) => ({ id: `node-${node}-0`, meshId: "mesh" }));

test("instances under an animated node are marked once, the weights-only node is not", () => {
  const rig = readRigLane(JSON.stringify(laneOf(fixture))).lane;
  const marked = rigAnimatedInstances(records, rig);
  expect(marked.map((record) => record.animated === true)).toEqual([true, true, true, false]);
  expect(rigAnimatedInstances(records, rig)[0]).toBe(marked[0]!);
  expect(rigAnimatedInstances(records, null)).toBe(records);
});

test("a posed instance is fitted where it is drawn", () => {
  const group = new Group();
  const root = new Group();
  const geometry = new BoxGeometry(2, 4, 6);
  root.userData = { world3dInstanceId: "node-0-0", world3dPosed: "deformed" };
  root.position.set(10, 0, 0);
  root.add(new Mesh(geometry, new MeshBasicMaterial()));
  group.add(root);
  group.userData.world3dPosedRoots = new Set([root]);
  const scene = worldDrawnScene(group as never, records.slice(0, 1), []);
  const expected = new Box3().setFromObject(root);
  const bounds = worldFitBoundsV1(scene.instances, scene.meshes, null)!;
  new Vector3(...bounds[0]).toArray().forEach((value, axis) => expect(value).toBeCloseTo(expected.min.getComponent(axis), 9));
  new Vector3(...bounds[1]).toArray().forEach((value, axis) => expect(value).toBeCloseTo(expected.max.getComponent(axis), 9));
  delete root.userData.world3dPosed;
  expect(worldDrawnScene(group as never, records, []).instances).toBe(records);
});
