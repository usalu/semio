/** 🚩️ The overset mark corpus recomputed with three's matrices: the square sits in the frame's lower right corner and turns with it. */
import { Matrix3, Vector2 } from "three";
import { describe, expect, it } from "vitest";
import corpus from "../overset.json" with { type: "json" };
import { oversetMark } from "../../🟦️.ts";

describe("layout overset mark corpus", () => {
  it("expects a ten pixel square in the turned lower right corner", () => {
    for (const row of corpus.cases) {
      const [x, y, width, height, rotation] = row.bounds as [number, number, number, number, number];
      const side = 10 / row.zoom, centre = new Vector2(x + width / 2, y + height / 2);
      const turn = new Matrix3().makeTranslation(centre.x, centre.y).multiply(new Matrix3().makeRotation(rotation)).multiply(new Matrix3().makeTranslation(-centre.x, -centre.y));
      const corners = [[-side, -side], [0, -side], [0, 0], [-side, 0]].map(([dx, dy]) => new Vector2(x + width + dx!, y + height + dy!).applyMatrix3(turn));
      corners.forEach((corner, at) => expect(corner.distanceTo(new Vector2(...(row.square[at] as [number, number]))), row.name).toBeLessThan(1e-6));
      const painted = oversetMark("frame", [x, y, width, height, rotation], row.zoom).segments.flatMap((segment) => ("to" in segment ? [new Vector2(segment.to[0], segment.to[1])] : []));
      expect(painted.length, row.name).toBe(16);
      painted.slice(0, 4).forEach((point, at) => expect(point.distanceTo(corners[at]!), row.name).toBeLessThan(1e-6));
    }
  });
});
