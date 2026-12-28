/** 🧪️ Width profiles against the shared cases; `d3-shape` is the independent monotone interpolation, `polygon-clipping` with `d3-polygon` the independent plain stroke and the painted plain stroke the reference for dashes. */
import { describe, expect, test } from "bun:test";
import { polygonContains } from "d3-polygon";
import { curveMonotoneX, line } from "d3-shape";
import polygonClipping, { type MultiPolygon } from "polygon-clipping";
import fixture from "../🧫️fixtures/🔣️.json";
import { inverse, type Matrix } from "../../../🟦️.ts";
import { decoratedOutline } from "../../../../🎬️scene/🎀️decoration/🟦️.ts";
import { addWidthStop, locate, profilePlan, moveWidthStop, nearestStop, profileOutline, removeWidthStop, resizeWidthStop, sampleWidth, validateWidthStops, widthHandles, type ProfileStyle, type WidthStop } from "../../🟦️.ts";

type Point = [number, number];
const even = (count: number): WidthStop[] => Array.from({ length: count }, (_, k) => ({ at: k / count, left: 1, right: 1 }));
const rows = (list: number[][]): WidthStop[] => list.map(([at, left, right]) => ({ at: at!, left: left!, right: right! }));
const winding = (rings: Point[][], [x, y]: Point): number => rings.reduce((total, ring) => total + ring.reduce((sum, a, k) => {
  const b = ring[(k + 1) % ring.length]!, side = (b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1]);
  return sum + (a[1] <= y && b[1] > y && side > 0 ? 1 : a[1] > y && b[1] <= y && side < 0 ? -1 : 0);
}, 0), 0);
const style = (row: { width: number; cap: string; join: string }): ProfileStyle => ({ width: row.width, cap: row.cap as ProfileStyle["cap"], join: row.join as ProfileStyle["join"], miterLimit: 4 });

function monotone(points: Point[]): (x: number) => number {
  const pieces: { x0: number; x1: number; ys: number[] }[] = [];
  let pen: Point = [0, 0];
  const context = {
    moveTo: (x: number, y: number) => { pen = [x, y]; },
    lineTo: (x: number, y: number) => { pieces.push({ x0: pen[0], x1: x, ys: [pen[1], pen[1] + (y - pen[1]) / 3, pen[1] + 2 * (y - pen[1]) / 3, y] }); pen = [x, y]; },
    bezierCurveTo: (_a: number, b: number, _c: number, d: number, x: number, y: number) => { pieces.push({ x0: pen[0], x1: x, ys: [pen[1], b, d, y] }); pen = [x, y]; },
    closePath: () => {},
  };
  line<Point>().curve(curveMonotoneX).context(context as unknown as CanvasRenderingContext2D)(points);
  return (x) => {
    const piece = pieces.find(piece => x <= piece.x1) ?? pieces.at(-1)!;
    const u = (x - piece.x0) / (piece.x1 - piece.x0), v = 1 - u;
    return v * v * v * piece.ys[0]! + 3 * v * v * u * piece.ys[1]! + 3 * v * u * u * piece.ys[2]! + u * u * u * piece.ys[3]!;
  };
}

describe("width profile", () => {
  test("validation", () => {
    for (const row of fixture.validation) expect(validateWidthStops("count" in row ? even(row.count!) : row.stops!) === null).toBe(row.valid);
    expect(validateWidthStops([{ at: Number.NaN, left: 1, right: 1 }])).not.toBeNull();
    expect(validateWidthStops([{ at: 0, left: Infinity, right: 1 }])).not.toBeNull();
  });
  test("samples", () => {
    for (const row of fixture.samples) row.at.forEach((at, k) => sampleWidth(row.stops, at).forEach((width, side) => expect(width).toBeCloseTo(row.widths[k]![side]!, 9)));
  });
  test("interpolation agrees with d3 monotone curves", () => {
    const stops = rows([[0.05, 0.2, 1], [0.2, 2, 1], [0.35, 2.5, 3], [0.7, 0.5, 3], [0.9, 0.6, 0]]);
    const left = monotone(stops.map(stop => [stop.at, stop.left])), right = monotone(stops.map(stop => [stop.at, stop.right]));
    for (let at = 0.05; at <= 0.9; at += 0.01) {
      const [l, r] = sampleWidth(stops, at);
      expect(l).toBeCloseTo(Math.max(0, left(at)), 9);
      expect(r).toBeCloseTo(Math.max(0, right(at)), 9);
    }
  });
  test("outlines", () => {
    for (const row of fixture.outlines) {
      const rings = profileOutline(row.points as Point[], row.closed, row.stops, style(row), 0.001);
      expect(rings.length).toBe(row.rings);
      if (row.area !== undefined) {
        const area = rings.reduce((total, ring) => total + ring.reduce((sum, a, k) => { const b = ring[(k + 1) % ring.length]!; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2, 0);
        expect(Math.abs(Math.abs(area) - row.area)).toBeLessThan(0.01);
      }
      for (const p of row.inside) expect(winding(rings, p as Point)).not.toBe(0);
      for (const p of row.outside) expect(winding(rings, p as Point)).toBe(0);
    }
  });
  test("a constant profile paints what the plain stroke paints", () => {
    const rect = (l: number, t: number, r: number, b: number): MultiPolygon => [[[[l, t], [r, t], [r, b], [l, b], [l, t]]]];
    const cases: { points: Point[]; closed: boolean; oracle: MultiPolygon }[] = [
      { points: [[0, 0], [10, 0], [10, 10]], closed: false, oracle: polygonClipping.union(rect(0, -1, 11, 1), rect(9, -1, 11, 10)) },
      { points: [[0, 0], [10, 0], [10, 10], [0, 10]], closed: true, oracle: polygonClipping.difference(rect(-1, -1, 11, 11), rect(1, 1, 9, 9)) },
    ];
    for (const { points, closed, oracle } of cases) {
      const rings = profileOutline(points, closed, [{ at: 0.5, left: 1, right: 1 }], { width: 2, cap: "butt", join: "miter", miterLimit: 4 }, 0.001);
      for (let x = -1.875; x < 12; x += 0.25) for (let y = -1.875; y < 12; y += 0.25) {
        const inside = oracle.some(([outer, ...holes]) => polygonContains(outer!, [x, y]) && !holes.some(hole => polygonContains(hole, [x, y])));
        expect(winding(rings, [x, y]) !== 0).toBe(inside);
      }
    }
  });
  test("dashed outlines", () => {
    for (const row of fixture.dashes) {
      const own = () => profileOutline(row.points as Point[], row.closed, row.stops, { ...style(row), dash: row.dash, dashOffset: row.offset }, 0.001);
      if (row.error !== undefined) { expect(own).toThrow(row.error); continue; }
      const rings = own();
      expect(rings.length).toBe(row.rings!);
      if (row.area !== undefined) {
        const area = rings.reduce((total, ring) => total + ring.reduce((sum, a, k) => { const b = ring[(k + 1) % ring.length]!; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2, 0);
        expect(Math.abs(Math.abs(area) - row.area)).toBeLessThan(row.areaTolerance ?? 0.01);
      }
      for (const p of row.inside!) expect(winding(rings, p as Point)).not.toBe(0);
      for (const p of row.outside!) expect(winding(rings, p as Point)).toBe(0);
    }
  });
  test("a constant width paints what the plain dashed stroke paints", () => {
    for (const row of fixture.dashes.filter(row => row.plain)) {
      const contour = (row.points as Point[]).map((to, k) => ({ kind: k === 0 ? "move" as const : "line" as const, to }));
      const plain = decoratedOutline(row.closed ? [...contour, { kind: "close" as const }] : contour, [1, 0, 0, 1, 0, 0], "nonzero", { width: row.width, cap: row.cap as "butt", join: "miter", dash: row.dash, dashOffset: row.offset }, 0.001) as Point[][];
      const rings = profileOutline(row.points as Point[], row.closed, [{ at: 0.5, left: 1, right: 1 }], { ...style(row), dash: row.dash, dashOffset: row.offset }, 0.001);
      for (let x = -1.875; x < 12; x += 0.25) for (let y = -1.875; y < 12; y += 0.25) expect(winding(rings, [x, y]) !== 0).toBe(winding(plain, [x, y]) !== 0);
    }
  });
  test("the shared consumer row is the kernel outline", () => {
    const row = fixture.consumers;
    const rings = profileOutline([[0, 0], [10, 0]], false, row.stroke.widthProfile, { width: row.stroke.width, cap: "butt", join: "miter", miterLimit: 4, dash: [], dashOffset: 0 }, 0.01);
    const area = rings.reduce((sum, ring) => sum + Math.abs(ring.reduce((total, a, k) => total + a[0] * ring[(k + 1) % ring.length]![1] - ring[(k + 1) % ring.length]![0] * a[1], 0)) / 2, 0);
    expect(area).toBeCloseTo(row.area, 9);
    for (const p of row.inside) expect(rings.some(ring => polygonContains(ring, p as Point))).toBe(true);
    for (const p of row.outside) expect(rings.some(ring => polygonContains(ring, p as Point))).toBe(false);
    const style: ProfileStyle = { width: row.stroke.width, cap: "butt", join: "miter", miterLimit: 4 };
    for (const step of row.ladder) {
      const points = Array.from({ length: step.count }, (_, k): Point => [k * step.spacing, 0]);
      const plan = profilePlan(points, false, row.stroke.widthProfile, { ...style, dash: step.dash }, row.tolerance);
      expect(plan === null ? "plain" : plan.tolerance === row.tolerance ? "fine" : "coarse").toBe(step.step);
    }
  });
  test("pointer queries", () => {
    for (const row of fixture.locate) {
      const found = locate(row.points as Point[], row.closed, row.pointer as Point)!;
      expect(found.at).toBeCloseTo(row.at, 9);
      expect(found.distance).toBeCloseTo(row.distance, 9);
      expect(found.side).toBe(row.side);
    }
    const stops = rows([[0, 1, 1], [0.5, 1, 1], [1, 1, 1]]);
    for (const row of fixture.nearest) expect(nearestStop(stops, row.at, row.reach)).toBe(row.index);
    expect(widthHandles([[0, 0], [10, 0]], false, 2, rows([[0.5, 2, 1]]))).toEqual([[[5, 0], [5, -2], [5, 1]]]);
  });
  test("finds and drags a stop in a rotated, zoomed view", () => {
    const row = fixture.view, view = row.matrix as Matrix, back = inverse(view)!;
    const map = (m: Matrix, [x, y]: Point): Point => [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
    const contour = row.points as Point[], stops = rows(row.stops);
    const press = locate(contour, false, map(back, row.press as Point))!;
    const scale = Math.sqrt(Math.abs(view[0] * view[3] - view[1] * view[2]));
    const index = nearestStop(stops, press.at, row.reachPixels / scale / 10)!;
    expect(index).toBe(row.index);
    const release = locate(contour, false, map(back, row.release as Point))!, factor = release.distance / (row.width / 2);
    const result = resizeWidthStop(moveWidthStop(stops, index, release.at), index, factor, factor);
    rows(row.result).forEach((expected, k) => { for (const key of ["at", "left", "right"] as const) expect(result[k]![key]).toBeCloseTo(expected[key], 9); });
    widthHandles(contour, false, row.width, stops)[index]!.forEach((handle, k) => map(view, handle).forEach((value, axis) => expect(value).toBeCloseTo(row.handles[k]![axis]!, 9)));
  });
  test("edits", () => {
    for (const row of fixture.edits) {
      const stops = rows(row.stops);
      let result: WidthStop[];
      if (row.edit === "add") {
        const added = addWidthStop(stops, row.at!)!;
        expect(added.index).toBe(row.index!);
        result = added.stops;
      } else result = row.edit === "move" ? moveWidthStop(stops, row.index!, row.at!) : row.edit === "resize" ? resizeWidthStop(stops, row.index!, row.left!, row.right!) : removeWidthStop(stops, row.index!);
      expect(result.length).toBe(row.result.length);
      rows(row.result).forEach((expected, k) => { for (const key of ["at", "left", "right"] as const) expect(result[k]![key]).toBeCloseTo(expected[key], 9); });
    }
    expect(addWidthStop(even(64), 0.999)).toBeNull();
  });
});
