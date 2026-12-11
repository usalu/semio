import { expect, test } from "bun:test";

import { WORLD3D_SCENE_LANES, type SceneLaneRef } from "@semio-tech/framework";
import { surfaceLaneTexts } from "./🟦️.ts";

const INSTANCES_KEY = "framework.scene.world3d.instances";
const SELECTION_KEY = "framework.scene.world3d.selection";

function leaf(id: number, value: string) {
  return { id, key: `leaf${id}`, component: { type: "text", value }, children: [] };
}

function stateOf(selection: string) {
  const instances = JSON.stringify([{ id: "a" }, { id: "b" }]);
  const wire = `${new TextEncoder().encode(selection).length}\n${selection}`;
  const nodes = new Map<number, unknown>([
    [1, { id: 1, key: "surface", component: { type: "surface" }, children: [2, 3] }],
    [2, { id: 2, key: INSTANCES_KEY, component: { type: "container" }, children: [4] }],
    [3, { id: 3, key: SELECTION_KEY, component: { type: "container" }, children: [5] }],
    [4, leaf(4, instances)],
    [5, leaf(5, wire)],
  ]);
  return { state: { nodes } as never, instances };
}

function declaredFor(instances: string): readonly SceneLaneRef[] {
  return [{ lane: "instances", bytes: new TextEncoder().encode(instances).length, hash: "0000000000000001" }];
}

test("a selection change re-reads only the overlay carrier and never the scene lanes", () => {
  const first = stateOf('{"ids":[]}');
  const declared = declaredFor(first.instances);
  const record = first.state.nodes.get(1) as never;
  const before = surfaceLaneTexts(record, first.state, declared, WORLD3D_SCENE_LANES);
  const picked = stateOf('{"ids":["a"]}');
  const after = surfaceLaneTexts(picked.state.nodes.get(1) as never, picked.state, declared, WORLD3D_SCENE_LANES);
  expect(before.get(SELECTION_KEY)).toBe('{"ids":[]}');
  expect(after.get(SELECTION_KEY)).toBe('{"ids":["a"]}');
  expect(after.get(INSTANCES_KEY)).toBe(before.get(INSTANCES_KEY));
  expect(declared).toEqual(declaredFor(first.instances));
});

test("an overlay carrier that has not fully arrived keeps the last complete selection", () => {
  const first = stateOf('{"ids":["a"]}');
  const declared = declaredFor(first.instances);
  surfaceLaneTexts(first.state.nodes.get(1) as never, first.state, declared, WORLD3D_SCENE_LANES);
  const torn = stateOf('{"ids":["a","b"]}');
  (torn.state.nodes as Map<number, unknown>).set(5, leaf(5, "99\n{\"ids\":["));
  const texts = surfaceLaneTexts(torn.state.nodes.get(1) as never, torn.state, declared, WORLD3D_SCENE_LANES);
  expect(texts.get(SELECTION_KEY)).toBe('{"ids":["a"]}');
});
