/** 🖊️ The pen geometry fixture, cross-checked against three.js curves. */
import { expect, test } from "bun:test";
import { CubicBezierCurve, EllipseCurve, LineCurve, Vector2, type Curve } from "three";
import { PenIndex, constrainAngle, continuePath, penPathEdit, penSegments, penTarget, pullHandles, type PenAnchor, type PenPull, type PenTarget } from "../../🟦️.ts";
import { type PathGeometrySegment } from "../../../../🟦️.ts";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🖊️pen/🔣️.json";

type Point = [number, number];
const anchors = (value: unknown) => value as PenAnchor[];
const segments = (value: unknown) => value as PathGeometrySegment[];
const vector = (point: readonly number[]) => new Vector2(point[0], point[1]);
const curves = (path: readonly PathGeometrySegment[]): Curve<Vector2>[] => {
  let from = vector([0, 0]);
  return path.flatMap((segment): Curve<Vector2>[] => {
    if (segment.kind === "close") return [];
    const start = from;
    from = vector(segment.to);
    if (segment.kind === "line") return [new LineCurve(start, from)];
    return segment.kind === "cubic" ? [new CubicBezierCurve(start, vector(segment.ctrl1), vector(segment.ctrl2), from)] : [];
  });
};
const close = (actual: unknown, expected: unknown): void => {
  if (typeof expected === "number") expect(actual as number).toBeCloseTo(expected, 6);
  else if (expected && typeof expected === "object") {
    expect(Object.keys(actual as object).sort()).toEqual(Object.keys(expected).sort());
    for (const [key, value] of Object.entries(expected)) close((actual as Record<string, unknown>)[key], value);
  } else expect(actual).toEqual(expected);
};

test("45 degree constraint keeps the length three.js measures", () => {
  for (const sample of cases.constrain) {
    const actual = constrainAngle(sample.origin as Point, sample.to as Point);
    actual.forEach((value, index) => expect(value).toBeCloseTo(sample.expected[index]!, 9));
    const before = vector(sample.to).sub(vector(sample.origin)), after = vector(actual).sub(vector(sample.origin));
    expect(after.length()).toBeCloseTo(before.length(), 9);
    const eighth = after.angle() / (Math.PI / 4);
    expect(Math.abs(eighth - Math.round(eighth))).toBeLessThan(1e-9);
  }
});

test("handle pulls", () => {
  for (const sample of cases.pull) expect(pullHandles(sample.anchor as PenAnchor, sample.pointer as Point, sample.pull as PenPull, sample.broken)).toEqual(sample.expected as PenAnchor);
});

test("anchor chains draw the curves three.js draws from the same handles", () => {
  for (const sample of cases.segments) {
    const actual = penSegments(anchors(sample.anchors), sample.closed);
    expect(actual).toEqual(segments(sample.expected));
    const chain = anchors(sample.anchors);
    const pairs = chain.slice(1).map((anchor, index) => [chain[index]!, anchor] as const);
    if (sample.closed) pairs.push([chain[chain.length - 1]!, chain[0]!]);
    const drawn = curves(actual);
    expect(drawn.length).toBe(pairs.length);
    pairs.forEach(([from, to], index) => {
      const oracle = new CubicBezierCurve(vector(from.point), vector(from.outgoing), vector(to.incoming), vector(to.point));
      expect(drawn[index]!.getLength()).toBeCloseTo(oracle.getLength(), 6);
      for (let step = 0; step <= 16; step++) expect(drawn[index]!.getPointAt(step / 16).distanceTo(oracle.getPointAt(step / 16))).toBeLessThan(0.05);
    });
  }
});

test("continuing an open path", () => {
  for (const sample of cases.continue) {
    const actual = continuePath(segments(sample.source), sample.fromStart, anchors(sample.anchors), sample.closed);
    expect(actual).toEqual(segments(sample.expected));
  }
  expect(() => continuePath(penSegments(anchors(cases.segments[0]!.anchors), true), false, anchors(cases.continue[0]!.anchors), false)).toThrow();
});

test("the pen finds anchors and segments", () => {
  for (const sample of cases.target) {
    const actual = penTarget(segments(sample.source), sample.point as Point, sample.tolerance);
    close(actual, sample.expected);
    const edge = actual?.kind === "segment" ? segments(sample.source)[actual.index]! : null;
    if (actual?.kind === "segment" && edge?.kind === "line") expect(curves(segments(sample.source))[actual.index - 1]!.getPoint(actual.t).distanceTo(vector(actual.at))).toBeLessThan(1e-6);
    if (actual?.kind === "segment" && edge?.kind === "arc") expect(new EllipseCurve(50, 0, 50, 50, Math.PI, 2 * Math.PI, false, 0).getPoint(actual.t).distanceTo(vector(actual.at))).toBeLessThan(1e-6);
  }
});

test("pen edits add, remove and convert anchors", () => {
  for (const sample of cases.edit) close(penPathEdit(segments(sample.source), sample.target as PenTarget, sample.convert), sample.expected);
});

test("one lookup finds the edge among many placed paths", () => {
  for (const sample of cases.index) {
    const index = new PenIndex();
    for (const path of sample.paths) {
      index.openPath(path.matrix);
      for (const segment of segments(path.segments)) index.push(segment);
    }
    close(index.nearest(sample.point as Point, sample.tolerance), sample.expected);
  }
});
