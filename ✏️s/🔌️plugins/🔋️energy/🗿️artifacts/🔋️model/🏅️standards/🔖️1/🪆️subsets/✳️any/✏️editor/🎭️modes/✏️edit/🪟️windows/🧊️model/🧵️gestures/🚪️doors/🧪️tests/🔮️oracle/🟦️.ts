/** 🔮️ Independent third-party check of the door fixture: sizes, containment and overlap are recomputed from the
 * fixture's inputs with `d3-polygon` and `polygon-clipping`, never with this repository's geometry.
 * @see https://github.com/d3/d3-polygon @see https://github.com/mfogel/polygon-clipping */
import { polygonArea } from "d3-polygon";
import polygonClipping, { type MultiPolygon, type Pair } from "polygon-clipping";
import { describe, expect, it } from "vitest";
import law from "../../🧫️fixtures/🔣️.json" with { type: "json" };

type Ring = Pair[];
const rect = ([x0, y0, x1, y1]: number[]): Ring => [[x0!, y0!], [x1!, y0!], [x1!, y1!], [x0!, y1!]];
const area = (points: Ring): number => Math.abs(polygonArea(points));
const total = (shape: MultiPolygon): number => shape.reduce((sum, polygon) => sum + area(polygon[0]!.slice(0, -1)), 0);
const wall = rect([0, 0, law.wall.width, law.wall.height]);
const shared = (a: Ring, b: Ring): number => total(polygonClipping.intersection([a], [b]));

describe("door fixture", () => {
  it("keeps every accepted door inside the wall", () => {
    for (const row of [...law.typed, ...law.clicked, ...law.dragged]) expect(shared(rect(row.rect), wall), row.name).toBeCloseTo(area(rect(row.rect)), 9);
  });

  it("sizes typed doors from their inputs", () => {
    for (const row of law.typed) {
      const left = row.offset ?? (law.wall.width - row.width) / 2;
      expect(area(rect(row.rect)), row.name).toBeCloseTo(area(rect([left, row.sill, left + row.width, row.sill + row.height])), 9);
    }
  });

  it("refuses only doors that are really defective", () => {
    for (const row of law.refused) {
      const door = rect(row.rect);
      const overlaps = shared(door, rect(law.window.rect)) > 1e-9;
      const outside = area(door) - shared(door, wall) > 1e-9;
      const sliver = row.width < 0.05 || row.height < 0.05;
      expect([overlaps, outside, sliver], row.name).toEqual([row.code.endsWith("overlaps"), row.code.endsWith("outside"), row.code.endsWith("too-small")]);
    }
  });

  it("leaves the door and the ratio window apart", () => {
    const { door, ratio, windowRect } = law.ratio;
    expect(shared(rect(windowRect), rect([door.offset, 0, door.offset + door.width, door.height]))).toBeCloseTo(0, 9);
    expect(area(rect(windowRect))).toBeCloseTo(ratio * area(wall), 9);
  });
});
