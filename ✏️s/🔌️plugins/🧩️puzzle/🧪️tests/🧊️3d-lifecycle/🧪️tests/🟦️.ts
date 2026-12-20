import { expect, test } from "vitest";
import { worldSurfaceSelectionDomV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { readPuzzle3dSelectedIdsV1 } from "../🎯️selection.ts";
import { readPuzzle3dInstancesV1 } from "../📐️instances.ts";
import fixture from "./🔣️.json";

test("the 3D lifecycle reads the selected IDs published by the world host", () => {
  for (const ids of fixture.selected) {
    expect(readPuzzle3dSelectedIdsV1(JSON.stringify(worldSurfaceSelectionDomV1({ ids }, {})))).toEqual(ids);
  }
});

test("missing selection data never confirms a clear selection", () => {
  expect(readPuzzle3dSelectedIdsV1(null)).toBeNull();
  for (const value of fixture.unavailable) {
    expect(readPuzzle3dSelectedIdsV1(JSON.stringify(value))).toBeNull();
  }
});

test("only the published instance list can confirm the world is blank", () => {
  expect(readPuzzle3dInstancesV1(null)).toBeNull();
  for (const value of fixture.invalidInstances) {
    expect(readPuzzle3dInstancesV1(JSON.stringify(value))).toBeNull();
  }
  for (const { observed, expected } of fixture.instances) {
    expect(readPuzzle3dInstancesV1(JSON.stringify(observed))).toEqual(expected);
  }
});
