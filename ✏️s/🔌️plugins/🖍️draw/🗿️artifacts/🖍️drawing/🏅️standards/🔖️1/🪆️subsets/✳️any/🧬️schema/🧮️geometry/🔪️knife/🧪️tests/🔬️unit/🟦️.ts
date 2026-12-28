/** 🧪️ The knife against the shared cases; closed shapes are split a second time by `polygon-clipping`, which removes a hair-thin strip along the trail. */
import { describe, expect, test } from "bun:test";
import { sumBy } from "lodash";
import polygonClipping, { type MultiPolygon } from "polygon-clipping";
import fixture from "../🧫️fixtures/🔣️.json";
import type { PathGeometrySegment as Segment } from "../../../../🟦️.ts";
import { inverse, type Matrix, type Point } from "../../../🟦️.ts";
import { bounded, cut, CutJob, KNIFE_TURN, KNIFE_UNIT_CEILING } from "../../🟦️.ts";

const WIDTH = 1e-6;
const rings = (segments: readonly Segment[]): [number, number][][] => {
  const out: [number, number][][] = [];
  let from: Point = [0, 0];
  for (const segment of segments) {
    if (segment.kind === "close") continue;
    if (segment.kind === "move") out.push([segment.to]);
    else if (segment.kind === "arc") {
      const start = Math.atan2(from[1], from[0]), turn = Math.atan2(from[0] * segment.to[1] - from[1] * segment.to[0], from[0] * segment.to[0] + from[1] * segment.to[1]);
      for (let step = 1; step <= 2048; step += 1) out.at(-1)!.push([segment.rx * Math.cos(start + (turn * step) / 2048), segment.rx * Math.sin(start + (turn * step) / 2048)]);
    } else out.at(-1)!.push(segment.to);
    from = segment.to;
  }
  return out;
};
const ringArea = (ring: readonly [number, number][]): number => ring.reduce((sum, a, at) => { const b = ring[(at + 1) % ring.length]!; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2;
const pieceArea = (segments: readonly Segment[]): number => Math.abs(sumBy(rings(segments), ringArea));
const areaOf = (region: MultiPolygon): number => sumBy(region, (polygon) => Math.abs(ringArea(polygon[0]!)) - sumBy(polygon.slice(1), (hole) => Math.abs(ringArea(hole))));
const shape = (segments: readonly Segment[], evenOdd: boolean): MultiPolygon => {
  const [first, ...others] = rings(segments).map((ring) => [ring]);
  return evenOdd ? polygonClipping.xor(first!, ...others) : polygonClipping.union(first!, ...others);
};
const strip = (trail: readonly Point[]): MultiPolygon[] => trail.slice(1).map((b, at) => {
  const a = trail[at]!, length = Math.hypot(b[0] - a[0], b[1] - a[1]), x = ((b[0] - a[0]) / length) * WIDTH, y = ((b[1] - a[1]) / length) * WIDTH;
  return [[[[a[0] - x - y, a[1] - y + x], [b[0] + x - y, b[1] + y + x], [b[0] + x + y, b[1] + y - x], [a[0] - x + y, a[1] - y - x]]]];
});
const sorted = (values: number[]): number[] => values.sort((a, b) => a - b);
const piecesOf = (result: ReturnType<typeof cut>): Segment[][] | null => {
  if (result === "resolve") throw new Error("needs resolving");
  return result;
};

describe("knife", () => {
  for (const row of fixture.closed) test(row.name, () => {
    const segments = row.segments as Segment[], trail = row.trail as unknown as Point[];
    const result = piecesOf(cut(segments, trail, row.evenOdd));
    const original = shape(segments, row.evenOdd);
    const split = trail.length < 2 ? original : polygonClipping.difference(original, ...strip(trail));
    if (row.areas === null) {
      expect(result).toBeNull();
      expect(split.length).toBe(original.length);
      return;
    }
    const areas = sorted(result!.map(pieceArea));
    expect(areas.length).toBe(row.areas.length);
    expect(split.length).toBe(row.areas.length);
    areas.forEach((area, at) => {
      expect(area).toBeCloseTo(row.areas![at]!, 2);
      expect(area).toBeCloseTo(sorted(split.map((polygon) => areaOf([polygon])))[at]!, 2);
    });
    expect(sumBy(areas)).toBeCloseTo(areaOf(original), 2);
  });
  for (const row of fixture.exact) test(row.name, () => {
    const result = piecesOf(cut(row.segments as Segment[], row.trail as unknown as Point[], true));
    if (row.pieces === null) return expect(result).toBeNull();
    expect(result!.length).toBe(row.pieces.length);
    result!.forEach((piece, at) => {
      const expected = row.pieces![at] as Segment[];
      expect(piece.map((segment) => segment.kind)).toEqual(expected.map((segment) => segment.kind));
      piece.forEach((segment, index) => Object.entries(expected[index]!).forEach(([key, value]) => {
        if (Array.isArray(value)) value.forEach((number, axis) => expect((segment as unknown as Record<string, number[]>)[key]![axis]).toBeCloseTo(number, 6));
      }));
    });
  });
  test("screen points under a rotated, zoomed view cut where drawn", () => {
    const [a, b, c, d, e, f] = inverse(fixture.view.matrix as Matrix)!;
    const trail = fixture.view.screen.map(([x, y]): Point => [a * x! + c * y! + e, b * x! + d * y! + f]);
    const result = piecesOf(cut(fixture.view.segments as Segment[], trail, true))!;
    expect(result.length).toBe(fixture.view.pieces.length);
    result.forEach((piece, at) => {
      const expected = fixture.view.pieces[at] as Segment[];
      expect(piece.map((segment) => segment.kind)).toEqual(expected.map((segment) => segment.kind));
      piece.forEach((segment, index) => {
        if (segment.kind !== "close") segment.to.forEach((value, axis) => expect(value).toBeCloseTo((expected[index] as { to: number[] }).to[axis]!, 6));
      });
    });
  });
  for (const row of fixture.resolve) test(row.name + " needs resolving", () => {
    expect(cut(row.segments as Segment[], row.trail as unknown as Point[], row.evenOdd)).toBe("resolve");
  });
  test("the united figure eight and squares cover what polygon-clipping unites", () => {
    for (const [raw, united] of [["figure eight under nonzero", "figure eight once united"], ["partly overlapping contours under nonzero", "overlapping squares once united"]]) {
      const source = fixture.resolve.find((row) => row.name === raw)!, result = fixture.closed.find((row) => row.name === united)!;
      expect(areaOf(shape(source.segments as Segment[], false))).toBeCloseTo(areaOf(shape(result.segments as Segment[], true)), 9);
    }
  });
  test("a bounded trail keeps its ends", () => {
    for (const row of fixture.bounded) expect<unknown>(bounded(row.points, row.limit)).toEqual(row.expected);
  });
  test("more than the crossing capacity is refused", () => {
    const segments = Array.from({ length: 1200 }, (_, at): Segment[] => { const x = Math.floor(at / 2) * 3 + (at % 2); return [{ kind: "move", to: [x, 0] }, { kind: "line", to: [x, 10] }]; }).flat();
    expect(() => cut(segments, [[-1, 5], [2000, 5]], true)).toThrow("drawing.knife.capacity");
  });
  test("turns of any size give the same answer and stay bounded", () => {
    for (const row of [...fixture.closed, ...fixture.resolve]) {
      const segments = row.segments as Segment[], trail = row.trail as unknown as Point[];
      for (const budget of [1, 7, KNIFE_TURN]) {
        const job = new CutJob(segments, trail, row.evenOdd);
        let before = job.progress();
        while (!job.advance(budget)) {
          expect(job.lastTurnCost()).toBeLessThan(budget + KNIFE_UNIT_CEILING);
          expect(job.progress().done >= before.done && job.progress().total === before.total).toBe(true);
          before = job.progress();
        }
        expect(job.finish()).toEqual(cut(segments, trail, row.evenOdd));
        expect(job.finish()).toBeUndefined();
      }
    }
  });
  test("near cuts are measured from the last kept one", () => {
    for (const row of fixture.nearCuts) {
      const pieces = cut(row.segments as Segment[], row.trail as unknown as Point[], true) as Segment[][];
      expect(pieces.map((piece) => (piece.at(-1) as { to: number[] }).to[0]!.toFixed(8))).toEqual(row.ends.map((end) => end.toFixed(8)));
    }
  });
  test("invalid input is refused", () => {
    for (const row of fixture.invalid) expect(() => cut(row.segments as Segment[], row.trail as unknown as Point[], true)).toThrow();
    expect(cut([], [[0, 0], [1, 1]], true)).toBeNull();
  });
});
