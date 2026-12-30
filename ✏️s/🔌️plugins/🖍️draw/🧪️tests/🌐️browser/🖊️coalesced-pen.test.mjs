import { expect, test } from "bun:test";
import fixture from "./🖊️coalesced-pen.json" with { type: "json" };
import { assertPenPathV1 } from "./🖊️coalesced-pen.mjs";

test("the pen oracle requires the intermediate zigzag, not only its endpoints", () => {
  const points = fixture.points.map(([x, y]) => [x * 1000, y * 1000]);
  const line = to => ({ kind: "line", to });
  const make = path => ({ kind: "path", transform: { x: 0, y: 0, scaleX: 1, scaleY: 1, rotation: 0, shear: 0 }, segments: [{ kind: "move", to: points[0] }, ...path.map(line)] });
  expect(() => assertPenPathV1(make(points.slice(1)), points, 7)).not.toThrow();
  expect(() => assertPenPathV1(make([points.at(-1)]), points, 7)).toThrow();
  expect(() => assertPenPathV1(make(points.slice(1).reverse()), points, 7)).toThrow();
});

test("the pen oracle independently samples fitted cubic curves", () => {
  const points = [[0, 0], [30, 30], [60, 0], [90, 30], [120, 0]];
  const curve = { kind: "path", transform: { x: 10, y: 20, scaleX: 1, scaleY: 1, rotation: 0, shear: 0 }, segments: [
    { kind: "move", to: points[0] },
    ...points.slice(1).map((to, i) => ({ kind: "cubic", ctrl1: points[i], ctrl2: to, to })),
  ] };
  expect(() => assertPenPathV1(curve, points.map(([x, y]) => [x + 10, y + 20]), 2)).not.toThrow();
  expect(() => assertPenPathV1(curve, [[10, 20], [40, -10], [130, 20]], 2)).toThrow();
});
