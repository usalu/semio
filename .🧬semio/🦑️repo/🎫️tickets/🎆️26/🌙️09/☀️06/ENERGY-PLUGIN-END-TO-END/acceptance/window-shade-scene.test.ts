import {expect, test} from "bun:test";
import {Vector3} from "three";
import fixture from "./window-shade-scene.json";
import {hasProjectionEdges, windowShadeScene} from "./window-shade-scene.ts";

test.each(fixture.cases)("world shade observation $name", row => {
  const result = windowShadeScene(row.meshes, row.instances);
  expect(result !== null).toBe(row.valid);
  if (row.name === "shade") {
    const positions = Object.values(result!)[0]!;
    const vertices = Array.from({length: 4}, (_, index) => new Vector3().fromArray(positions, index * 3));
    expect(vertices[0]!.distanceTo(vertices[1]!)).toBe(1);
    expect(vertices[1]!.distanceTo(vertices[2]!)).toBe(1);
    expect(vertices[1]!.clone().sub(vertices[0]!).cross(vertices[2]!.clone().sub(vertices[0]!)).length()).toBe(1);
  }
});

test("projection requires both parallel edges and four distinct corners", () => {
  const positions = fixture.cases[1]!.meshes[0]!.data.positions;
  expect(hasProjectionEdges(positions, 1)).toBe(true);
  expect(hasProjectionEdges(positions, Math.SQRT2)).toBe(false);
  expect(hasProjectionEdges([0,0,0, 1,0,0, 1,1,0, 0,0,0, 1,1,0, 0,2,0], 1)).toBe(false);
});
