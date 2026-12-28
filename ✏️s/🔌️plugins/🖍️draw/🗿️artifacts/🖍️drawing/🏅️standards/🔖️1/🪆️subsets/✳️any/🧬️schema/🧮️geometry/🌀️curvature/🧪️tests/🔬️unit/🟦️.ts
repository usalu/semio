/** 🧪️ Hobby splines against the shared cases; the angles are solved a second time with mathjs `lusolve` over the unreduced system (both angles of every chord), and circles are sampled with three.js against the exact bound `√(1 + (1−cos π/n)³ / (27 (1+cos π/n))) − 1`. */
import { describe, expect, test } from "bun:test";
import { inv, lusolve, multiply } from "mathjs";
import { CubicBezierCurve, Vector2 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import { curvatureHit, curvaturePath, curvaturePreview, type CurvaturePoint } from "../../🟦️";

type Point = [number, number];
type Segment = ReturnType<typeof curvaturePath>[number];

function close(actual: unknown, expected: unknown, name: string): void {
  if (typeof expected === "number") return void expect(actual as number, name).toBeCloseTo(expected, 9);
  if (expected === null || typeof expected !== "object") return void expect(actual, name).toEqual(expected);
  expect(Object.keys(actual as object).sort(), name).toEqual(Object.keys(expected).sort());
  for (const [key, value] of Object.entries(expected)) close((actual as Record<string, unknown>)[key], value, name);
}

function runs(points: readonly CurvaturePoint[], closed: boolean): { run: number[]; cyclic: boolean }[] {
  const count = points.length;
  const breaks = points.flatMap((point, at) => (point.corner || (!closed && (at === 0 || at === count - 1)) ? [at] : []));
  if (breaks.length === 0) return [{ run: points.map((_, at) => at), cyclic: true }];
  return breaks.slice(0, closed ? breaks.length : -1).map((start, at) => {
    const end = breaks[(at + 1) % breaks.length]!, span = ((end + count - start - 1) % count) + 1;
    return { run: Array.from({ length: span + 1 }, (_, step) => (start + step) % count), cyclic: false };
  });
}

function dense(points: readonly Point[], cyclic: boolean): [number, number][] {
  const count = points.length, chords = cyclic ? count : count - 1;
  const chord = (at: number): Point => [points[(at + 1) % count]![0] - points[at]![0], points[(at + 1) % count]![1] - points[at]![1]];
  const length = (at: number) => Math.hypot(...chord(at));
  const matrix: number[][] = [], right: number[] = [];
  const row = (entries: [number, number][], value: number) => {
    const line = new Array<number>(2 * chords).fill(0);
    for (const [column, entry] of entries) line[column] = line[column]! + entry;
    matrix.push(line);
    right.push(value);
  };
  for (let at = cyclic ? 0 : 1; at < chords; at += 1) {
    const before = (at + chords - 1) % chords, a = chord(before), b = chord(at);
    const psi = Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]);
    row([[2 * at, 1], [2 * before + 1, 1]], -psi);
    row([[2 * before, 2 / length(before)], [2 * before + 1, -4 / length(before)], [2 * at + 1, -2 / length(at)], [2 * at, 4 / length(at)]], 0);
  }
  if (!cyclic) {
    row([[0, 1], [1, -1]], 0);
    row([[2 * chords - 1, 1], [2 * chords - 2, -1]], 0);
  }
  const solution = (lusolve(matrix, right) as number[][]).map((entry) => entry[0]!);
  return Array.from({ length: chords }, (_, at) => [solution[2 * at]!, solution[2 * at + 1]!]);
}

const speed = (t: number, p: number) => (2 + Math.SQRT2 * (Math.sin(t) - Math.sin(p) / 16) * (Math.sin(p) - Math.sin(t) / 16) * (Math.cos(t) - Math.cos(p))) / (3 * (1 + ((Math.sqrt(5) - 1) / 2) * Math.cos(t) + ((3 - Math.sqrt(5)) / 2) * Math.cos(p)));
const offset = (from: Point, to: Point, angle: number, factor: number): Point => new Vector2(to[0] - from[0], to[1] - from[1]).rotateAround(new Vector2(), angle).multiplyScalar(factor).toArray() as Point;

function controls(segment: Segment, from: Point): [Point, Point] {
  if (segment.kind === "cubic") return [segment.ctrl1, segment.ctrl2];
  const to = (segment as { to: Point }).to;
  return [new Vector2(...from).lerp(new Vector2(...to), 1 / 3).toArray() as Point, new Vector2(...from).lerp(new Vector2(...to), 2 / 3).toArray() as Point];
}

describe("curvature", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) close(curvaturePath(row.points as CurvaturePoint[], row.closed), row.segments, row.name);
  });

  test("passes through every point, turns smoothly and solves the dense system", () => {
    for (const row of fixture.shapes) {
      const points = row.points as CurvaturePoint[], count = points.length, segments = curvaturePath(points, row.closed);
      const chords = row.closed ? count : count - 1;
      expect(segments.length, row.name).toBe(1 + chords + (row.closed ? 1 : 0));
      for (let at = 0; at < chords; at += 1) expect((segments[at + 1] as { to: Point }).to, row.name).toEqual(points[(at + 1) % count]!.point);
      for (const [at, point] of points.entries()) {
        if (point.corner || (!row.closed && (at === 0 || at === count - 1))) continue;
        const before = (at + chords - 1) % chords;
        const incoming = controls(segments[before + 1]!, points[before]!.point)[1], outgoing = controls(segments[at + 1]!, point.point)[0];
        const a = new Vector2(...point.point).sub(new Vector2(...incoming)).normalize(), b = new Vector2(...outgoing).sub(new Vector2(...point.point)).normalize();
        expect(a.cross(b), row.name).toBeCloseTo(0, 9);
        expect(a.dot(b), row.name).toBeCloseTo(1, 9);
      }
      for (const { run, cyclic } of runs(points, row.closed)) {
        const corners = run.map((at) => points[at]!.point);
        if (!cyclic && corners.length === 2) continue;
        dense(corners, cyclic).forEach(([theta, phi], step) => {
          const from = corners[step]!, to = corners[(step + 1) % corners.length]!;
          const out = offset(from, to, theta, speed(theta, phi)), back = offset(from, to, -phi, speed(phi, theta));
          const [first, second] = controls(segments[run[step]! + 1]!, from);
          close(first, [from[0] + out[0], from[1] + out[1]], row.name);
          close(second, [to[0] - back[0], to[1] - back[1]], row.name);
        });
      }
    }
  });

  test("equally spaced points on a circle stay within the exact bound", () => {
    for (const count of fixture.circles) {
      const radius = 100;
      const points = Array.from({ length: count }, (_, at): CurvaturePoint => ({ point: [radius * Math.cos((2 * Math.PI * at) / count), radius * Math.sin((2 * Math.PI * at) / count)], corner: false }));
      const cosine = Math.cos(Math.PI / count), bound = radius * Math.sqrt(1 + (1 - cosine) ** 3 / (27 * (1 + cosine)));
      const segments = curvaturePath(points, true);
      let worst = 0;
      for (let at = 0; at < count; at += 1) {
        const segment = segments[at + 1] as { ctrl1: Point; ctrl2: Point; to: Point };
        const curve = new CubicBezierCurve(new Vector2(...points[at]!.point), new Vector2(...segment.ctrl1), new Vector2(...segment.ctrl2), new Vector2(...segment.to));
        for (const t of [0.5 - Math.sqrt(3) / 6, 0.5 + Math.sqrt(3) / 6, ...Array.from({ length: 33 }, (_, step) => step / 32)]) {
          const reached = curve.getPoint(t).length();
          expect(reached).toBeGreaterThanOrEqual(radius - 1e-9);
          expect(reached).toBeLessThanOrEqual(bound + 1e-9);
          worst = Math.max(worst, reached);
        }
      }
      expect(worst).toBeCloseTo(bound, 9);
    }
  });

  test("screen points go through the whole inverse view matrix", () => {
    for (const row of fixture.views) {
      const [a, b, c, d, e, f] = row.view as [number, number, number, number, number, number];
      const back = inv([[a, c, e], [b, d, f], [0, 0, 1]]);
      const inDocument = ([x, y]: number[]): Point => (multiply(back, [x!, y!, 1]) as number[]).slice(0, 2) as Point;
      const points = row.screen.map((point): CurvaturePoint => ({ point: inDocument(point), corner: false }));
      close(curvaturePath(points, false), row.segments, row.name);
      for (const pick of row.picks) expect(curvatureHit(points, inDocument(pick.screen), row.pickPixels / Math.hypot(a, b)), row.name).toBe(pick.index);
    }
  });

  test("the pointer extends the draft", () => {
    for (const row of fixture.previews) {
      const draft = curvaturePreview(row.points as CurvaturePoint[], row.pointer as Point | null, row.closed);
      expect(draft.pointer, row.name).toBe(row.segment);
      if (draft.pointer !== null) expect((draft.segments[draft.pointer] as { to: Point }).to).toEqual(row.pointer as Point);
    }
  });

  test("bounded, finite and hit-testable", () => {
    const many = Array.from({ length: 400 }, (_, at): CurvaturePoint => ({ point: [at, (at % 7) * 3], corner: false }));
    expect(curvaturePath(many, false).length).toBe(256);
    expect(curvaturePath([{ point: [NaN, 0], corner: false }], false)).toEqual([]);
    expect(curvatureHit(many, [10, 9], 1)).toBe(10);
    expect(curvatureHit(many, [-50, 0], 1)).toBeNull();
  });
});
