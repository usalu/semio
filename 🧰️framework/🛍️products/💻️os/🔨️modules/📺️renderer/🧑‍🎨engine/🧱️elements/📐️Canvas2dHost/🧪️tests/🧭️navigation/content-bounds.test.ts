import { expect, test } from "bun:test";
import { Box2, CubicBezierCurve, EllipseCurve, Matrix3, QuadraticBezierCurve, Vector2 } from "three";
import { canvasContentBoundsV1 } from "../../🧭️navigation/📐️content-bounds/🟦️.ts";
import fixture from "../🧫️fixtures/🧭️navigation.json";
import imageFit from "../🧫️fixtures/image-fit.json";
import imageRotationFit from "../🧫️fixtures/rotated-image-fit.json";
import overlayFit from "../🧫️fixtures/overlay-fit.json";
import hiddenFit from "../🧫️fixtures/hidden-fit.json";
import arcFit from "../🧫️fixtures/arc-fit.json";
import bezierFit from "../🧫️fixtures/bezier-fit.json";

test("fit accumulates a large authored path and skips non-finite points", () => {
  const { count, xStride, yPeriod, expected } = fixture.largeFit;
  const points = Array.from({ length: count }, (_, n) =>
    [(n - count / 2) * xStride, n % yPeriod - Math.floor(yPeriod / 2)] as const,
  );
  const box = new Box2().setFromPoints(points.map(([x, y]) => new Vector2(x, y)));
  expect([box.min.x, box.min.y, box.max.x, box.max.y]).toEqual(expected);
  expect<readonly number[] | null>(canvasContentBoundsV1([{ points: [...points, [Number.NaN, 0], [0, Infinity]] }])).toEqual(expected);
});

for (const row of imageFit) test(`viewport fit preserves image extent for ${row.name}`, () => {
  const [a, b, c, d, e, f] = row.matrix as [number, number, number, number, number, number];
  const matrix = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
  const corners = [[0, 0], [row.width, 0], [0, row.height], [row.width, row.height]];
  const box = new Box2().setFromPoints(corners.map(([x, y]) => new Vector2(x, y).applyMatrix3(matrix)));
  const layer = { id: "image", transform: row.matrix, image: { assetId: "image", width: row.width, height: row.height } };
  expect(canvasContentBoundsV1([layer] as never, new Set(["image"]))).toEqual([box.min.x, box.min.y, box.max.x, box.max.y]);
});

for (const row of imageRotationFit) test(`viewport fit preserves ${row.name}`, () => {
  const { x, y, width, height, angle, expected } = row;
  const center = new Vector2(x + width / 2, y + height / 2);
  const corners = [[x, y], [x + width, y], [x, y + height], [x + width, y + height]];
  const box = new Box2().setFromPoints(corners.map(([left, top]) => new Vector2(left, top).rotateAround(center, angle)));
  const bounds = canvasContentBoundsV1([{ kind: "image", dataUrl: "data:image/png;base64,AA==", rotation: angle, base: { x, y, width, height } }]);
  expect(bounds).not.toBeNull();
  const sampled = [box.min.x, box.min.y, box.max.x, box.max.y];
  for (let i = 0; i < expected.length; i++) {
    expect(sampled[i]!).toBeCloseTo(expected[i]!, 8);
    expect(bounds![i]!).toBeCloseTo(expected[i]!, 8);
  }
});

test("viewport fit uses the same dimensions as paint when an image omits its size", () => {
  const matrix = new Matrix3().set(0, -1, 150, 1, 0, -40, 0, 0, 1);
  const corners = [[0, 0], [24, 0], [0, 64], [24, 64]];
  const box = new Box2().setFromPoints(corners.map(([x, y]) => new Vector2(x, y).applyMatrix3(matrix)));
  expect(canvasContentBoundsV1([{ transform: [0, 1, -1, 0, 150, -40], width: 24, image: { assetId: "image" } }])).toEqual([box.min.x, box.min.y, box.max.x, box.max.y]);
});

test("hidden geometry does not participate in the streaming fit", () => {
  expect<readonly number[] | null>(canvasContentBoundsV1(hiddenFit.layers as never)).toEqual(hiddenFit.expected);
  expect(canvasContentBoundsV1(hiddenFit.layers as never, new Set(["hidden"]))).toBeNull();
});

for (const row of arcFit) test(`fit includes the painted extent of ${row.name}`, () => {
  const [a, b, c, d, e, f] = row.matrix as [number, number, number, number, number, number];
  const matrix = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
  const reference = new EllipseCurve(0, 0, row.correctedRadius[0], row.correctedRadius[1], Math.PI, 0, !row.sweep);
  const box = new Box2().setFromPoints(reference.getPoints(8192).map(point => point.applyMatrix3(matrix)));
  const bounds = canvasContentBoundsV1([{ transform: row.matrix, segments: [
    { kind: "move", to: [-10, 0] },
    { kind: "arc", to: [10, 0], rx: row.rx, ry: row.ry, rotation: 0, largeArc: false, sweep: row.sweep },
  ] }]);
  expect(bounds).not.toBeNull();
  const sampled = [box.min.x, box.min.y, box.max.x, box.max.y];
  for (let i = 0; i < row.expected.length; i++) {
    expect(sampled[i]!).toBeCloseTo(row.expected[i]!, 5);
    expect(bounds![i]!).toBeCloseTo(row.expected[i]!, 5);
  }
});

for (const row of bezierFit) test(`fit uses the painted Bézier extrema for ${row.name}`, () => {
  const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = row.matrix ?? [];
  const matrix = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
  const vectors = row.points.map(([x, y]) => new Vector2(x, y));
  const reference = row.kind === "quad"
    ? new QuadraticBezierCurve(vectors[0]!, vectors[1]!, vectors[2]!)
    : new CubicBezierCurve(vectors[0]!, vectors[1]!, vectors[2]!, vectors[3]!);
  const box = new Box2().setFromPoints(reference.getPoints(8192).map(point => point.applyMatrix3(matrix)));
  const [from, first, second, end] = row.points as [number, number][];
  const segment = row.kind === "quad"
    ? { kind: "quad" as const, ctrl: first!, to: second! }
    : { kind: "cubic" as const, ctrl1: first!, ctrl2: second!, to: end! };
  const bounds = canvasContentBoundsV1([{ transform: row.matrix, segments: [{ kind: "move", to: from! }, segment] }]);
  const sampled = [box.min.x, box.min.y, box.max.x, box.max.y];
  expect(bounds).not.toBeNull();
  row.expected.forEach((value, i) => {
    expect(sampled[i]!).toBeCloseTo(value, 5);
    expect(bounds![i]!).toBeCloseTo(value, 5);
  });
});

test("fit uses authored layers and the artboard even while a distant overlay is visible", () => {
  const box = new Box2().setFromPoints(overlayFit.layers.slice(0, 2).flatMap(layer => layer.points.map(([x, y]) => new Vector2(x, y))));
  expect([box.min.x, box.min.y, box.max.x, box.max.y]).toEqual(overlayFit.expected);
  expect<readonly number[] | null>(canvasContentBoundsV1(overlayFit.layers as never)).toEqual(overlayFit.expected);
  expect(canvasContentBoundsV1(overlayFit.layers as never, new Set(["measure"]))).toBeNull();
});
