import { expect, test } from "bun:test";
import { Curve, CurvePath, EllipseCurve, LineCurve3, Vector3 } from "three";
import fixture from "../🧫️fixtures/🧭️modelling/🔣️.json";

const row = (name: string) => fixture.cases.find((row) => row.name === name)! as unknown as { input: Record<string, never>; expect: Record<string, never>[] };

const wanted = (name: string, channel: string, kind = "length") => row(name).expect.find((entry) => entry["channel"] === channel && kind in entry)![kind] as unknown as number;

const close = (actual: number, expected: number) => expect(Math.abs(actual - expected)).toBeLessThanOrEqual(1e-5 * Math.max(1, Math.abs(expected)));

const line = (from: number[], to: number[]) => new LineCurve3(new Vector3(...from), new Vector3(...to));

const arc = (from: number, to: number, x = 1, y = x) => new EllipseCurve(0, 0, x, y, from, to, false, 0);

const measured = (curve: Curve<Vector3> | Curve<{ x: number; y: number; distanceTo(other: never): number }>, from: number, to: number, steps = 20000) => {
  let length = 0;
  let last = curve.getPointAt(from) as Vector3;
  for (let step = 1; step <= steps; step++) {
    const next = curve.getPointAt(from + ((to - from) * step) / steps) as Vector3;
    length += last.distanceTo(next);
    last = next;
  }
  return length;
};

const turn = Math.PI * 2;

test("three.js reproduces the trimmed lengths", () => {
  const straight = line([0, 0, 0], [10, 0, 0]);
  const circle = arc(0, turn);
  circle.arcLengthDivisions = 20000;
  close(measured(straight, 0.2, 0.7), wanted("trim swaps a reversed range on a line", "result"));
  close(measured(straight, 0, 0.7), wanted("trim limits a range to the curve", "result"));
  close(measured(circle, 0.75, 1) + measured(circle, 0, 0.25), wanted("trim runs through the seam of a circle", "result"));
});

test("three.js reproduces the length of a chain given out of order", () => {
  const chain = new CurvePath<Vector3>();
  chain.add(line([0, 0, 0], [1, 0, 0]));
  chain.add(line([1, 0, 0], [1, 1, 0]));
  chain.add(line([1, 1, 0], [2, 1, 0]));
  close(chain.getLength(), wanted("join orders curves given out of order", "wire"));
});

test("three.js reproduces the lengths of the split parts", () => {
  const straight = line([0, 0, 0], [10, 0, 0]);
  [[0, 0.2], [0.2, 0.5], [0.5, 1]].forEach(([from, to], index) => close(measured(straight, from!, to!), wanted("split a line twice", `curves.${index}`)));
  const circle = arc(0, turn);
  circle.arcLengthDivisions = 20000;
  close(measured(circle, 0.25, 0.75), wanted("split a circle in two", "curves.0"));
  close(measured(circle, 0, 1), wanted("split a circle in two", "curves"));
});

test("three.js reproduces the extended lengths", () => {
  close(line([-1, 0, 0], [12, 0, 0]).getLength(), wanted("extend a line at both ends", "result"));
  const half = arc(0, Math.PI);
  half.arcLengthDivisions = 20000;
  close(half.getLength(), wanted("extend an arc along its circle", "result"));
  const whole = arc(0, turn);
  whole.arcLengthDivisions = 20000;
  close(whole.getLength(), wanted("extend an arc stops at the full circle", "result"));
  const corner = new CurvePath<Vector3>();
  corner.add(line([-1, 0, 0], [1, 0, 0]));
  corner.add(line([1, 0, 0], [1, 2, 0]));
  close(corner.getLength(), wanted("extend both ends of a wire", "result"));
});

test("the extended elliptic arc stays on its ellipse and three.js reproduces its length", () => {
  const half = arc(0, Math.PI, 2, 1);
  half.arcLengthDivisions = 20000;
  close(half.getLength(), wanted("extend an elliptic arc along its ellipse", "result"));
  for (const point of half.getSpacedPoints(32)) close((point.x / 2) ** 2 + point.y ** 2, 1);
  const whole = arc(0, turn, 2, 1);
  whole.arcLengthDivisions = 20000;
  close(whole.getLength(), wanted("extend an elliptic arc stops at the full ellipse", "result"));
});

test("three.js reproduces the length of the extended helix", () => {
  class Helix extends Curve<Vector3> {
    override getPoint(share: number, target = new Vector3()) {
      return target.set(Math.cos(2 * turn * share), Math.sin(2 * turn * share), 2 * share);
    }
  }
  const helix = new Helix();
  helix.arcLengthDivisions = 40000;
  close(helix.getLength(), wanted("extend a helix along itself", "result"));
});

test("three.js reproduces the length of a wire whose helix end was extended", () => {
  class Helix extends Curve<Vector3> {
    override getPoint(share: number, target = new Vector3()) {
      return target.set(Math.cos(2 * turn * share), Math.sin(2 * turn * share), 2 * share);
    }
  }
  const wire = new CurvePath<Vector3>();
  wire.add(line([0, 0, 0], [1, 0, 0]));
  const helix = new Helix();
  helix.arcLengthDivisions = 40000;
  wire.add(helix);
  close(wire.getLength(), wanted("extend the helix end of a wire", "result"));
});
