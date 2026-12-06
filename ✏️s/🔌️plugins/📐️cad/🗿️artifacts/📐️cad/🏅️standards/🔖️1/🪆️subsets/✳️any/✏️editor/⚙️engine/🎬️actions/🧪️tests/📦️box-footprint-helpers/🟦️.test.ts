import { describe, expect, it } from "vitest";
import type { Vec3 } from "@semio-tech/framework/3d";
import { BOX_FOOTPRINT_ACTION_IDS, boxFootprintPatch, executeActionCapability, modelDefinitionActionRegistry } from "../../🏃️action-execution/🟦️.ts";

const near = (actual: unknown, expected: readonly number[]): void => {
  expect(actual).toHaveLength(expected.length);
  (actual as readonly number[]).forEach((value, index) => expect(value).toBeCloseTo(expected[index]!, 9));
};

describe("box footprint helpers", () => {
  it("snaps a square footprint around the origin toward the pointer", () => {
    const patch = boxFootprintPatch("box.snapSquareFootprint", { origin: [1, 1, 0] }, { point: [-1, 2.5, 0] })!;
    near(patch.origin, [1, 1, 0]);
    near(patch.corner, [-1, 3, 0]);
  });

  it("rubbers a rectangle and a square from the center", () => {
    const bag = { rectCenter: [5, 5, 0] };
    const rectangle = boxFootprintPatch("box.rubberCornerFromCenter", bag, { point: [4, 3.5, 0] })!;
    near(rectangle.origin, [4, 3.5, 0]);
    near(rectangle.corner, [6, 6.5, 0]);
    const square = boxFootprintPatch("box.rubberSquareFromCenter", bag, { point: [7, 6, 0] })!;
    near(square.origin, [3, 3, 0]);
    near(square.corner, [7, 7, 0]);
  });

  it("squares the footprint and takes its side as the cube height", () => {
    const patch = boxFootprintPatch("box.setCubeHeightFromFootprint", { origin: [0, 0, 0], corner: [2, 3, 0] }, undefined)!;
    near(patch.corner, [3, 3, 0]);
    expect(patch.height).toBe(3);
  });

  it("builds the three-point footprint in the frame of the first edge", () => {
    const bag = { p0: [0, 0, 0], p1: [4, 3, 0] };
    const left = boxFootprintPatch("box.tripletCommit", bag, { point: [0.4, 2.8, 0] })!;
    near(left.origin, [0, 0, 0]);
    near(left.corner, [5, 2, 0]);
    expect(left.yaw).toBeCloseTo(Math.atan2(3, 4), 12);
    const right = boxFootprintPatch("box.tripletRubber", bag, { point: [0.8 + 0.9, 0.6 - 1.2, 0] as Vec3 })!;
    near(right.origin, [0.9, -1.2, 0]);
    near(right.corner, [5.9, 0.3, 0]);
    expect(boxFootprintPatch("box.tripletRubber", { p0: [1, 1, 0], p1: [1, 1, 0] }, { point: [2, 2, 0] })).toBeUndefined();
  });

  it("lifts the peak and finalizes the vertical-first footprint", () => {
    near(boxFootprintPatch("box.initPeakAboveOrigin", { origin: [1, 1, 0] }, undefined)!.peak, [1, 1, 0.25]);
    near(boxFootprintPatch("box.peakFromOriginZ", { origin: [1, 1, 0] }, { point: [9, 9, 3] })!.peak, [1, 1, 3]);
    near(boxFootprintPatch("box.verticalRubberCorner", { origin: [1, 1, 0] }, { point: [4, 3, 7] })!.corner, [4, 3, 0]);
    const down = boxFootprintPatch("box.verticalFinalizeFootprint", { origin: [1, 1, 0], peak: [1, 1, -2] }, { point: [-1, 0, 0] })!;
    near(down.origin, [1, 1, -2]);
    near(down.corner, [-1, 0, 0]);
    expect(down.height).toBe(2);
    expect(boxFootprintPatch("box.peakFromOriginZ", {}, { point: [0, 0, 1] })).toBeUndefined();
  });

  it("derives the corner of a typed length and width", () => {
    near(boxFootprintPatch("box.cornerFromLengthWidth", { origin: [1, 1, 0] }, { length: -4, width: 2.5 })!.corner, [-3, 3.5, 0]);
    near(boxFootprintPatch("box.cornerFromLengthWidth", { origin: [1, 1, 0] }, { value: [4, 2.5] })!.corner, [5, 3.5, 0]);
    expect(boxFootprintPatch("box.cornerFromLengthWidth", { origin: [1, 1, 0] }, { length: 4 })).toBeUndefined();
  });

  it("runs every helper through the action registry as a context patch", async () => {
    const registry = modelDefinitionActionRegistry();
    const ctx = { kernel: {}, preview: {}, model: {} } as never;
    for (const id of BOX_FOOTPRINT_ACTION_IDS) expect(registry.has(id)).toBe(true);
    const result = (await executeActionCapability("box.snapSquareFootprint", { __context: { origin: [0, 0, 0] }, __event: { point: [3, 1, 0] } }, {}, ctx)) as { patch?: { set?: Record<string, unknown> } };
    near(result.patch?.set?.corner, [3, 3, 0]);
  });
});
