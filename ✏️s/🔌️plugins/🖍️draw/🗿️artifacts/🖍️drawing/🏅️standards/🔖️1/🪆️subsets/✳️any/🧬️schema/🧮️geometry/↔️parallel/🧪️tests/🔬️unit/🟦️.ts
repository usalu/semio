/** 🧪️ One-sided offsets against the shared cases; `three` independently measures distances to the source and the source arc. */
import { describe, expect, test } from "bun:test";
import { CubicBezierCurve, Line3, Vector2, Vector3 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import type { PathGeometrySegment as Segment } from "../../../../🟦️.ts";
import { parallel, ParallelJob, type ParallelJoin } from "../../🟦️.ts";

type Point = [number, number];
const path = (name: string) => (fixture.paths as unknown as Record<string, Segment[]>)[name]!;
function pieces(name: string, distance: number, join: string): Point[][] {
  const output: Point[][] = [];
  for (const segment of parallel(path(name), distance, join as ParallelJoin, 0.01)) {
    if (segment.kind === "move") output.push([segment.to]);
    else if (segment.kind === "line") output.at(-1)!.push(segment.to);
    else throw new Error(segment.kind);
  }
  return output;
}

describe("parallel", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) {
      const own = pieces(row.path, row.distance, row.join);
      expect(own.map(piece => piece.length)).toEqual(row.pieces.map(piece => piece.length));
      own.forEach((piece, i) => piece.forEach((point, k) => expect(Math.hypot(point[0] - row.pieces[i]![k]![0]!, point[1] - row.pieces[i]![k]![1]!)).toBeLessThan(row.tolerance ?? 1e-6)));
    }
  });
  test("a parallel of an arc is an arc of another radius", () => {
    const [start, c1, c2, end] = [[10, 0], [10, 5.522847498307936], [5.522847498307936, 10], [0, 10]].map(([x, y]) => new Vector2(x, y));
    const source = new CubicBezierCurve(start, c1, c2, end).getPoints(4000);
    for (const row of fixture.arcs) {
      const own = pieces(row.path, row.distance, "miter");
      if (row.radius === null) { expect(own).toEqual([]); continue; }
      expect(own.length).toBe(1);
      for (const [x, y] of own[0]!) {
        expect(Math.abs(Math.hypot(x, y) - row.radius)).toBeLessThan(0.03);
        const point = new Vector2(x, y);
        expect(Math.abs(Math.min(...source.map(other => other.distanceTo(point))) - Math.abs(row.distance))).toBeLessThan(0.03);
      }
    }
  });
  test("nothing comes closer than the distance", () => {
    for (const row of fixture.clearances) {
      const anchors = path(row.path).flatMap(segment => (segment.kind === "close" ? [] : [new Vector3(...segment.to, 0)]));
      const edges = anchors.slice(1).map((to, k) => new Line3(anchors[k]!, to));
      const own = pieces(row.path, row.distance, row.join);
      expect(own.length).toBeGreaterThan(0);
      for (const piece of own) for (let k = 1; k < piece.length; k++) for (let step = 0; step <= 20; step++) {
        const t = step / 20, p = new Vector3(piece[k - 1]![0] + (piece[k]![0] - piece[k - 1]![0]) * t, piece[k - 1]![1] + (piece[k]![1] - piece[k - 1]![1]) * t, 0);
        expect(Math.min(...edges.map(edge => edge.closestPointToPoint(p, true, new Vector3()).distanceTo(p)))).toBeGreaterThan(Math.abs(row.distance) - 0.05);
      }
    }
  });
  test("a job reports its progress", () => {
    const job = new ParallelJob(path("slot"), -1, "miter", 0.01);
    expect(job.advance(1)).toBe(false);
    expect(job.progress()[0]).toBe(1);
    while (!job.advance(3));
    expect(job.progress()[0]).toBe(job.progress()[1]);
    expect(parallel(path("line"), Number.NaN, "miter", 0.01)).toEqual([]);
  });
});
