// @vitest-environment node
/** 🧪️ Verifies the drawing-plane producer contract and transformed bounds. */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { Box3, Vector3 } from "three";
import { mergeWorldDrawingBoundsV1, worldDrawingCornersV1, worldDrawingPlanesV1 } from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
describe("drawing planes", () => {
  it("preserves producer layers and interaction data", () => {
    const [plane] = worldDrawingPlanesV1(JSON.stringify(fixture.input));
    expect(plane).toEqual(fixture.input[0]);
    expect(new Vector3(...plane!.axisX).cross(new Vector3(...plane!.axisY)).toArray()).toEqual([0, 0, 1]);
  });
  it("ignores malformed and degenerate data", () => {
    expect(worldDrawingPlanesV1("{")).toEqual([]);
    expect(worldDrawingPlanesV1(JSON.stringify([{ id: "bad", origin: [0], layers: [] }]))).toEqual([]);
    expect(worldDrawingPlanesV1(JSON.stringify([{ id: "flat", interactionId: "flat", origin: [0, 0, 0], axisX: [1, 0, 0], axisY: [2, 0, 0], layers: [] }]))).toEqual([]);
  });
  it("bounds projected rectangles against Three.js", () => {
    const [plane] = worldDrawingPlanesV1(JSON.stringify(fixture.input));
    const points = worldDrawingCornersV1(plane!, [3, 4, 13, 9]);
    const box = new Box3().setFromPoints(points.map(point => new Vector3().fromArray(point)));
    expect(mergeWorldDrawingBoundsV1(null, points.map(point => [point, point]))).toEqual([box.min.toArray(), box.max.toArray()]);
  });
});
