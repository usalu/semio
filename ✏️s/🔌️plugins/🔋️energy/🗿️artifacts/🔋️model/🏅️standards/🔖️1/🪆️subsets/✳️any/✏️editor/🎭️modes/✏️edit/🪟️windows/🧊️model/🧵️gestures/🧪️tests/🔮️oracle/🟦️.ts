/** 🔮️ Independent third-party check of the direct-editing fixture: every expected number is recomputed from the fixture's
 * inputs with `d3-polygon` (areas, hulls of nothing but the given points) and `polygon-clipping` (containment, overlap
 * and shared area), never with this repository's geometry. The Rust laws hold the implementation to the same numbers.
 * @see https://github.com/d3/d3-polygon @see https://github.com/mfogel/polygon-clipping */
import { polygonArea } from "d3-polygon";
import polygonClipping, { type MultiPolygon, type Pair } from "polygon-clipping";
import { describe, expect, it } from "vitest";
import law from "../../🧫️fixtures/🔣️.json" with { type: "json" };

type Ring = Pair[];
const ring = (points: number[][]): Ring => points.map((point) => [point[0]!, point[1]!]);
const area = (points: Ring): number => Math.abs(polygonArea(points));
const total = (shape: MultiPolygon): number => shape.reduce((sum, polygon) => sum + polygon.reduce((inner, loop, index) => inner + (index === 0 ? 1 : -1) * area(loop.slice(0, -1)), 0), 0);
const rect = (x0: number, y0: number, x1: number, y1: number): Ring => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
const edges = (points: Ring): [Pair, Pair][] => points.map((point, index) => [point, points[(index + 1) % points.length]!]);
const lengths = (points: Ring): number[] => edges(points).map(([a, b]) => Math.hypot(b[0] - a[0], b[1] - a[1]));

describe("direct editing fixture", () => {
  it("states the area, volume and wall areas of every drawn footprint", () => {
    for (const row of law.draw) {
      const footprint = ring(row.footprint);
      expect(area(footprint), row.name).toBeCloseTo(row.area, 9);
      expect(area(footprint) * row.height, row.name).toBeCloseTo(row.volume, 9);
      expect(lengths(footprint).map((length) => length * row.height).sort((a, b) => a - b), row.name).toEqual([...row.wallAreas].sort((a, b) => a - b));
    }
  });

  it("refuses only footprints that are really defective", () => {
    for (const row of law.refusedFootprints) {
      const footprint = ring(row.footprint);
      if (row.code.endsWith("self-intersecting")) expect(total(polygonClipping.union([footprint])), row.name).not.toBeCloseTo(area(footprint), 6);
      if (row.code.endsWith("too-small")) expect(area(footprint), row.name).toBeLessThan(0.01);
      if (row.code.endsWith("zone-overlaps")) expect(total(polygonClipping.intersection([footprint], [ring(row.beside!)])), row.name).toBeGreaterThan(0.01);
    }
  });

  it("places every accepted window inside its wall and no refused one", () => {
    const { wall, cases, ratios } = law.windows;
    const outline = rect(0, 0, wall.width, wall.height);
    for (const row of cases) {
      const left = row.offset ?? (wall.width - row.width) / 2;
      const window = rect(left, row.sill, left + row.width, row.sill + row.height);
      if ("rect" in row && row.rect) {
        expect(window.flat(), row.name).toEqual(rect(row.rect[0]!, row.rect[1]!, row.rect[2]!, row.rect[3]!).flat());
        expect(total(polygonClipping.difference([window], [outline])), row.name).toBeCloseTo(0, 9);
      } else if (row.code!.endsWith("window-outside")) {
        expect(total(polygonClipping.difference([window], [outline])), row.name).toBeGreaterThan(0);
      }
    }
    for (const row of ratios) {
      const share = row.ratio * area(outline);
      if ("area" in row) expect(share).toBeCloseTo(row.area!, 9);
      if (row.code?.endsWith("ratio-too-large")) expect(share).toBeGreaterThan((wall.width - 0.1) * (wall.height - 0.1));
    }
  });

  it("states the area and volume a pushed wall leaves behind", () => {
    for (const row of law.moves) {
      const footprint = ring(row.footprint);
      const [a, b] = edges(footprint)[row.wall]!;
      const along = [b[0] - a[0], b[1] - a[1]] as const;
      const size = Math.hypot(...along);
      const outward = [along[1] / size, -along[0] / size] as const;
      const push = row.delta[0]! * outward[0] + row.delta[1]! * outward[1];
      const moved = footprint.map((point): Pair => ((point[0] === a[0] && point[1] === a[1]) || (point[0] === b[0] && point[1] === b[1]) ? [point[0] + outward[0] * push, point[1] + outward[1] * push] : point));
      expect(total(polygonClipping.xor([moved], [ring(row.moved)])), row.name).toBeCloseTo(0, 9);
      expect(area(moved), row.name).toBeCloseTo(row.area, 9);
      expect(area(moved) * row.height, row.name).toBeCloseTo(row.volume, 9);
    }
  });

  it("states the wall area two neighbouring zones share", () => {
    for (const row of law.matches) {
      const [first, second] = row.zones.map(ring) as [Ring, Ring];
      let shared = 0;
      for (const [a, b] of edges(first)) {
        for (const [c, d] of edges(second)) {
          const vertical = a[0] === b[0] && c[0] === d[0] && a[0] === c[0];
          const horizontal = a[1] === b[1] && c[1] === d[1] && a[1] === c[1];
          if (!vertical && !horizontal) continue;
          const axis = vertical ? 1 : 0;
          const span = (p: Pair, q: Pair): Ring => rect(Math.min(p[axis], q[axis]), 0, Math.max(p[axis], q[axis]), row.height);
          shared += total(polygonClipping.intersection([span(a, b)], [span(c, d)]));
        }
      }
      expect(shared, row.name).toBeCloseTo(row.interzoneArea, 9);
      expect(total(polygonClipping.intersection([first], [second])), row.name).toBeCloseTo(0, 9);
    }
  });
});
