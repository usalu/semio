/** 🧪️ Verifies drawing bounds against the shared fixtures and Three.js. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { Box3, Vector3 } from "three";
import { mergeWorldDrawingBoundsV1 } from "../🟦️.ts";

const cases = JSON.parse(readFileSync(resolve(import.meta.dirname, "./bounds.json"), "utf8"));
describe("drawing bounds", () => {
  it("unions world and drawing boxes", () => {
    for (const { base, drawings, expected } of cases) {
      expect(mergeWorldDrawingBoundsV1(base, drawings)).toEqual(expected);
      const box = new Box3();
      for (const bounds of [base, ...drawings]) if (bounds) box.union(new Box3(new Vector3().fromArray(bounds[0]), new Vector3().fromArray(bounds[1])));
      expect(box.isEmpty() ? null : [box.min.toArray(), box.max.toArray()]).toEqual(expected);
    }
  });
});

import { isWorldDrawingRectV1, worldDrawingCornersV1, worldDrawingPlanesV1 } from "../🟦️.ts";
const planes = JSON.parse(readFileSync(resolve(import.meta.dirname, "./🌐️planes.json"), "utf8"));
describe("drawing planes", () => {
  it("preserves producer data and agrees with Three.js projection", () => {
    const [plane] = worldDrawingPlanesV1(JSON.stringify([planes.plane]));
    expect(plane).toEqual(planes.plane);
    const corners = worldDrawingCornersV1(plane!, plane!.bounds!);
    expect(corners).toEqual(planes.corners);
    const [l, t, r, b] = plane!.bounds!;
    expect([[l,t],[r,t],[r,b],[l,b]].map(([x,y]) => new Vector3().fromArray(plane!.origin).addScaledVector(new Vector3().fromArray(plane!.axisX), x!).addScaledVector(new Vector3().fromArray(plane!.axisY), y!).toArray())).toEqual(planes.corners);
  });
  it("rejects malformed, degenerate, and invalid rectangles", () => {
    expect(worldDrawingPlanesV1("{")).toEqual([]);
    for (const change of [{axisX:[0,0,0]}, {axisX:[0,0,2]}, {bounds:[0,0,0,1]}, {layers:[null]}]) expect(worldDrawingPlanesV1(JSON.stringify([{...planes.plane,...change}]))).toEqual([]);
    expect(isWorldDrawingRectV1([0,0,1,1])).toBe(true);
    expect(isWorldDrawingRectV1([0,0,Infinity,1])).toBe(false);
  });
});
