// 🧰️ Contour flattening and area measures the example tests share.

import { expect } from "bun:test";
import { polygonArea } from "d3-polygon";
import polygonClipping from "polygon-clipping";

export type Point = [number, number];
export type Ring = Point[];
export type Segment = { Line: { to: Point } } | { Arc: { to: Point; bulge: number } } | { Cubic: { control1: Point; control2: Point; to: Point } };
export type Contour = { start: Point; segments: Segment[] };
export type Outline = { Rectangle: { width: number; height: number } } | { Contour: Contour };
export type Orientation = "Fixed" | "Free" | { Step: { degrees: number } } | { List: { degrees: number[] } };
export type Zone = { id: string; kind: "Defect" | { Quality: { grade: number } }; outline: Contour };
export type Stock = {
  id: string; outline: Outline; holes: Contour[]; zones: Zone[]; quantity: number; material?: string; thickness?: number; remnant: boolean;
  margin: { left: number; right: number; top: number; bottom: number };
};
export type Part = {
  id: string; outline: Contour; holes: Contour[]; quantity: number; orientation: Orientation; mirrorable: boolean; grainDegrees?: number;
  material?: string; thickness?: number; allowedStockIds: string[]; minimumGrade?: number; group?: string;
};
export type Problem = { parts: Part[]; stock: Stock[]; rules: { spacing: number; guillotine: boolean; partInHole: boolean; objective: string }; placements: unknown[] };

export const clip = polygonClipping;
const STEPS = 48;

/** 〰️ The closed polygon of a contour, without a repeated end point. */
export function contourRing(contour: Contour): Ring {
  const ring: Ring = [contour.start];
  for (const segment of contour.segments) {
    const [x0, y0] = ring[ring.length - 1]!;
    if ("Line" in segment) ring.push(segment.Line.to);
    else if ("Cubic" in segment) {
      const { control1, control2, to } = segment.Cubic;
      for (let step = 1; step <= STEPS; step++) {
        const t = step / STEPS;
        const u = 1 - t;
        const at = (axis: 0 | 1, from: number) => u * u * u * from + 3 * u * u * t * control1[axis] + 3 * u * t * t * control2[axis] + t * t * t * to[axis];
        ring.push(step === STEPS ? to : [at(0, x0), at(1, y0)]);
      }
    } else {
      const { to, bulge } = segment.Arc;
      const [dx, dy] = [to[0] - x0, to[1] - y0];
      const sweep = 4 * Math.atan(bulge);
      const offset = 1 / (2 * Math.tan(sweep / 2));
      const [cx, cy] = [x0 + dx / 2 - dy * offset, y0 + dy / 2 + dx * offset];
      const radius = Math.hypot(x0 - cx, y0 - cy);
      const from = Math.atan2(y0 - cy, x0 - cx);
      for (let step = 1; step <= STEPS; step++) {
        const angle = from + (sweep * step) / STEPS;
        ring.push(step === STEPS ? to : [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)]);
      }
    }
  }
  const [first, last] = [ring[0]!, ring[ring.length - 1]!];
  if (first[0] === last[0] && first[1] === last[1]) ring.pop();
  return ring;
}

export function stockRing(outline: Outline): Ring {
  if ("Contour" in outline) return contourRing(outline.Contour);
  const { width, height } = outline.Rectangle;
  return [[0, 0], [width, 0], [width, height], [0, height]];
}

/** 📐️ Unsigned shoelace area. */
export function area(ring: Ring): number {
  return Math.abs(ring.reduce((sum, [x, y], index) => sum + x * ring[(index + 1) % ring.length]![1] - ring[(index + 1) % ring.length]![0] * y, 0)) / 2;
}

export function regionArea(region: ReturnType<typeof polygonClipping.union>): number {
  return region.reduce((sum, polygon) => sum + polygon.reduce((inner, ring, index) => inner + (index === 0 ? 1 : -1) * Math.abs(polygonArea(ring as Ring)), 0), 0);
}

const side = ([ax, ay]: Point, [bx, by]: Point, [cx, cy]: Point) => Math.sign((bx - ax) * (cy - ay) - (by - ay) * (cx - ax));
const within = (a: Point, b: Point, p: Point) => Math.min(a[0], b[0]) <= p[0] && p[0] <= Math.max(a[0], b[0]) && Math.min(a[1], b[1]) <= p[1] && p[1] <= Math.max(a[1], b[1]);

function touches(a: Point, b: Point, c: Point, d: Point): boolean {
  const [abc, abd, cda, cdb] = [side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b)];
  if (abc * abd < 0 && cda * cdb < 0) return true;
  return (abc === 0 && within(a, b, c)) || (abd === 0 && within(a, b, d)) || (cda === 0 && within(c, d, a)) || (cdb === 0 && within(c, d, b));
}

/** ✅️ A contour is finite, non-degenerate and simple, and both third-party libraries agree on its area. */
export function checkContour(ring: Ring): Ring {
  expect(ring.length).toBeGreaterThanOrEqual(3);
  expect(ring.flat().every(Number.isFinite)).toBe(true);
  let crossings = 0;
  for (let i = 0; i < ring.length; i++) {
    for (let j = i + 2; j < ring.length; j++) {
      if (i === 0 && j === ring.length - 1) continue;
      if (touches(ring[i]!, ring[i + 1]!, ring[j]!, ring[(j + 1) % ring.length]!)) crossings++;
    }
  }
  expect(crossings).toBe(0);
  const union = polygonClipping.union([ring]);
  expect(union.length).toBe(1);
  expect(union[0]!.length).toBe(1);
  expect(area(ring)).toBeGreaterThan(1);
  expect(regionArea(union)).toBeCloseTo(area(ring), 3);
  expect(Math.abs(polygonArea(ring))).toBeCloseTo(area(ring), 3);
  return ring;
}

export function rotate(ring: Ring, degrees: number): Ring {
  const [cos, sin] = [Math.cos((degrees * Math.PI) / 180), Math.sin((degrees * Math.PI) / 180)];
  return ring.map(([x, y]) => [cos * x - sin * y, sin * x + cos * y]);
}

export function bounds(ring: Ring): [number, number] {
  const [xs, ys] = [ring.map(([x]) => x), ring.map(([, y]) => y)];
  return [Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)];
}

export function orientations(orientation: Orientation): number[] {
  if (orientation === "Fixed") return [0];
  if (orientation === "Free") return Array.from({ length: 72 }, (_, index) => index * 5);
  if ("List" in orientation) return orientation.List.degrees;
  return Array.from({ length: Math.ceil(360 / orientation.Step.degrees) }, (_, index) => index * orientation.Step.degrees);
}

/** 🟩️ The stock area a part requiring `grade` may use: outline minus holes, defects and lower zones. */
export function usableRegion(stock: Stock, grade: number): ReturnType<typeof polygonClipping.union> {
  const blocked = [...stock.holes, ...stock.zones.filter((zone) => zone.kind === "Defect" || zone.kind.Quality.grade < grade).map((zone) => zone.outline)];
  const outline = polygonClipping.union([stockRing(stock.outline)]);
  return blocked.length === 0 ? outline : polygonClipping.difference(outline, ...blocked.map((contour) => [contourRing(contour)]));
}
