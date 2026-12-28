/** 🧪️ Live corners against the shared cases; areas are closed forms, and `three` independently measures the curves and their tangency. */
import { describe, expect, test } from "bun:test";
import { CubicBezierCurve, ShapeUtils, Vector2 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import type { PathGeometrySegment as Segment } from "../../../../🟦️.ts";
import type { PathEdit } from "../../../✏️editing/🟦️.ts";
import { adoptCorners, remap, roundCorners, RoundingJob, validateCorners, type Corner } from "../../🟦️.ts";

const corners = (rows: number[][]): Corner[] => rows.map(([index, radius]) => ({ index: index!, radius: radius! }));
const path = (name: string) => (fixture.paths as unknown as Record<string, Segment[]>)[name]!;
const vector = (p: number[]) => new Vector2(p[0], p[1]);

function samples(segments: readonly Segment[]): Vector2[] {
  const output: Vector2[] = [];
  let pen = new Vector2();
  for (const segment of segments) {
    if (segment.kind === "cubic") output.push(...new CubicBezierCurve(pen, vector(segment.ctrl1), vector(segment.ctrl2), vector(segment.to)).getPoints(2000).slice(1));
    else if (segment.kind === "move" || segment.kind === "line") output.push(vector(segment.to));
    if (segment.kind !== "close") pen = vector(segment.to);
  }
  return output;
}
const area = (segments: readonly Segment[]) => Math.abs(ShapeUtils.area(samples(segments)));
const same = (own: Corner[], expected: Corner[]) => {
  expect(own.map(corner => corner.index)).toEqual(expected.map(corner => corner.index));
  own.forEach((corner, k) => expect(corner.radius).toBeCloseTo(expected[k]!.radius, 6));
};

describe("corner rounding", () => {
  test("outlines", () => {
    for (const row of fixture.outlines) {
      const result = roundCorners(path(row.path), corners(row.corners));
      same(result.applied, corners(row.applied));
      expect(result.segments.map(segment => ({ move: "M", line: "L", cubic: "C", close: "Z", quad: "Q", arc: "A" })[segment.kind]).join("")).toBe(row.kinds);
      const anchors = result.segments.flatMap(segment => (segment.kind === "close" ? [] : [segment.to]));
      expect(anchors.length).toBe(row.anchors.length);
      anchors.forEach((anchor, k) => expect(vector(anchor).distanceTo(vector(row.anchors[k]!))).toBeLessThan(0.01));
      if (row.area !== undefined) expect(Math.abs(area(result.segments) - row.area)).toBeLessThan(1e-4);
    }
  });
  test("a job fits one corner per turn and answers the same", () => {
    for (const row of fixture.outlines) {
      const job = new RoundingJob(path(row.path), corners(row.corners));
      let turns = 0;
      while (!job.advance(1)) expect(job.progress()[0]).toBe(++turns);
      expect(job.progress()[0]).toBe(job.progress()[1]);
      expect(job.finish()).toEqual(roundCorners(path(row.path), corners(row.corners)));
    }
    const job = new RoundingJob(path("square"), corners(fixture.outlines[1]!.corners));
    let samples = 0;
    while (!job.sample(1)) samples++;
    expect([samples, job.progress()]).toEqual([3, [0, 8]]);
    expect(job.advance(1)).toBe(false);
    expect(job.progress()).toEqual([1, 8]);
  });
  test("a rounded square loses (4 - pi) r squared", () => {
    const row = fixture.outlines[1]!;
    expect(Math.abs(100 - area(roundCorners(path(row.path), corners(row.corners)).segments) - (4 - Math.PI) * 4)).toBeLessThan(0.01);
  });
  test("the circle between a line and a curve touches both", () => {
    const center = new Vector2(Math.sqrt(60), 2);
    const arc = new CubicBezierCurve(vector([10, 0]), vector([10, 5.522847498307936]), vector([5.522847498307936, 10]), vector([0, 10]));
    expect(Math.min(...arc.getPoints(20000).map(point => point.distanceTo(center)))).toBeCloseTo(2, 2);
    const result = roundCorners(path("lineAndArc"), corners([[1, 2]]));
    for (const point of samples(result.segments.slice(1, 4)).slice(1)) expect(point.distanceTo(center)).toBeCloseTo(2, 1);
  });
  test("a closed contour with every corner rounded has no kink", () => {
    for (const row of fixture.smooth) {
      const result = roundCorners(path(row.path), corners(row.corners));
      expect(result.applied.length).toBe(2);
      let pen = new Vector2();
      const ends: [Vector2, Vector2][] = [];
      for (const segment of result.segments) {
        if (segment.kind === "cubic") ends.push([vector(segment.ctrl1).sub(pen), vector(segment.to).sub(vector(segment.ctrl2))]);
        if (segment.kind !== "close") pen = vector(segment.to);
      }
      ends.forEach(([, into], k) => { const out = ends[(k + 1) % ends.length]![0]; expect(Math.abs(Math.atan2(into.cross(out), into.dot(out)))).toBeLessThan(0.02); });
    }
  });
  test("validation", () => {
    for (const row of fixture.validation) expect(validateCorners(row.segments, corners(row.corners)) === null).toBe(row.valid);
    expect(validateCorners(2, [{ index: 0, radius: Number.NaN }])).not.toBeNull();
  });
  test("an assembled path adopts the radii of its parts", () => {
    for (const row of fixture.adopt) same(adoptCorners(row.sources.map(source => [path(source.path), corners(source.corners), "matrix" in source ? source.matrix as number[] : [1, 0, 0, 1, 0, 0]] as const), row.piece as unknown as Segment[]), corners(row.expected));
  });
  test("radii follow path edits", () => {
    for (const row of fixture.remap) same(remap(path(row.path), corners(row.corners), row.edit as PathEdit), corners(row.expected));
  });
});
