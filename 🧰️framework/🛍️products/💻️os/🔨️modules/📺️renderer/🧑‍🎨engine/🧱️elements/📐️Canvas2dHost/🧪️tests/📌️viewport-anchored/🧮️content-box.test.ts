import { Database } from "bun:sqlite";
import { Box2, CubicBezierCurve, EllipseCurve, Matrix3, QuadraticBezierCurve, Vector2 } from "three";
import { expect, test } from "bun:test";
import { canvasContentBox, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";
import fixture from "./🔣️.json";
import bezierFit from "../🧫️fixtures/bezier-fit.json";

for (const row of fixture.boundsCases) test(row.name, () => {
  expect(canvasContentBox(row.layers as unknown as CanvasSceneNode[])).toEqual(row.expected);
});

test("nested directional effects expand the retained scene bounds without losing the opposite edge", () => {
  const { source: [left, top, right, bottom], effects, expected } = fixture.nestedEffect;
  const layers = [{
    segments: [{ kind: "move", to: [left, top] }, { kind: "line", to: [right, bottom] }],
    groups: effects.map(effect => ({ effect })),
  }];
  expect(canvasContentBox(layers as unknown as CanvasSceneNode[], 0)).toEqual(expected);
});

test("dense path bounds agree with SQLite extrema", () => {
  const segments = Array.from({ length: fixture.dense.count }, (_, x) => ({ to: [x, x % 11] }));
  using database = new Database(":memory:");
  const row = database.query<{ left: number; top: number; right: number; bottom: number }, [string]>(
    "select min(json_extract(value, '$.to[0]')) as left, min(json_extract(value, '$.to[1]')) as top, max(json_extract(value, '$.to[0]')) as right, max(json_extract(value, '$.to[1]')) as bottom from json_each(?1)"
  ).get(JSON.stringify(segments))!;
  const expected = [row.left, row.top, row.right, row.bottom];
  expect(expected).toEqual(fixture.dense.expected);
  expect(canvasContentBox([{ segments }] as unknown as CanvasSceneNode[])).toEqual(expected);
});

test("an empty or entirely anchored scope keeps the empty bounds", () => {
  expect(canvasContentBox([])).toEqual([Infinity, Infinity, -Infinity, -Infinity]);
  expect(canvasContentBox([{ viewportAnchored: true, text: {} }] as unknown as CanvasSceneNode[])).toEqual([Infinity, Infinity, -Infinity, -Infinity]);
});

test("effect and preview bounds enclose radius-corrected SVG arcs under an affine transform", () => {
  const { radius, authoredRadius, expected, from, to, matrix } = fixture.correctedArc;
  const [a, b, c, d, e, f] = matrix as [number, number, number, number, number, number];
  const transform = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
  const oracle = new EllipseCurve(0, 0, radius, radius, Math.PI, 0, false);
  const box = new Box2().setFromPoints(oracle.getPoints(32768).map(point => point.applyMatrix3(transform)));
  const got = canvasContentBox([{ transform: matrix, segments: [
    { kind: "move", to: from as [number, number] },
    { kind: "arc", to: to as [number, number], rx: authoredRadius, ry: authoredRadius, rotation: 0, largeArc: false, sweep: true },
  ] }]);
  expect(got).not.toBeNull();
  const sampled = [box.min.x, box.min.y, box.max.x, box.max.y];
  for (let i = 0; i < expected.length; i++) {
    expect(sampled[i]!).toBeCloseTo(expected[i]!, 5);
    expect(got![i]!).toBeCloseTo(expected[i]!, 5);
  }
});

for (const row of bezierFit) test(`effects allocate for the painted extent of ${row.name}`, () => {
  const [a, b, c, d, e, f] = row.matrix as [number, number, number, number, number, number];
  const transform = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
  const vectors = row.points.map(([x, y]) => new Vector2(x, y));
  const reference = row.kind === "quad"
    ? new QuadraticBezierCurve(vectors[0]!, vectors[1]!, vectors[2]!)
    : new CubicBezierCurve(vectors[0]!, vectors[1]!, vectors[2]!, vectors[3]!);
  const box = new Box2().setFromPoints(reference.getPoints(8192).map(point => point.applyMatrix3(transform)));
  const [from, first, second, end] = row.points as [number, number][];
  const segment = row.kind === "quad"
    ? { kind: "quad" as const, ctrl: first!, to: second! }
    : { kind: "cubic" as const, ctrl1: first!, ctrl2: second!, to: end! };
  const bounds = canvasContentBox([{ transform: row.matrix, segments: [{ kind: "move", to: from! }, segment] }]);
  expect(bounds).not.toBeNull();
  const sampled = [box.min.x, box.min.y, box.max.x, box.max.y];
  for (let i = 0; i < row.expected.length; i++) {
    expect(sampled[i]!).toBeCloseTo(row.expected[i]!, 5);
    expect(bounds![i]!).toBeCloseTo(row.expected[i]!, 5);
  }
});
