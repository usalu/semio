/** 🎯️ The region-of-interest fixture computed with mathjs (meeting point of the viewing axes, weighted percentile box). */
import { expect, test } from "bun:test";
import { add, det, distance, identity, lusolve, matrix, multiply, subtract } from "mathjs";
import fixture from "../🧫️fixtures/🎯️region-of-interest.json";

type Point = number[];
type View = { centre: Point; axis: Point; halfTangent: number };

const unit = (v: Point) => v.map((value) => value / Math.hypot(...v));
const steps = (low: number, high: number, step: number) => Array.from({ length: Math.round((high - low) / step) + 1 }, (_, index) => low + index * step);

const region = (points: Point[], views: View[]) => {
  let system = matrix([[0, 0, 0], [0, 0, 0], [0, 0, 0]]);
  let right = [0, 0, 0];
  for (const view of views) {
    const projector = subtract(identity(3), matrix(view.axis.map((a) => view.axis.map((b) => a * b))));
    system = add(system, multiply(projector, 1 / views.length)) as typeof system;
    right = add(right, multiply(multiply(projector, 1 / views.length), view.centre).valueOf() as number[]) as number[];
  }
  let chosen = points;
  if ((det(system) as number) >= 0.03) {
    const focus = (lusolve(system, right).valueOf() as number[][]).map(([value]) => value);
    const radii = views.map((view) => (distance(view.centre, focus) as number) * view.halfTangent).sort((a, b) => a - b);
    chosen = points.filter((point) => (distance(point, focus) as number) <= radii[Math.floor(radii.length / 2)]);
  }
  const trim = Math.floor(chosen.length / 50);
  const axes = [0, 1, 2].map((axis) => chosen.map((point) => point[axis]).sort((a, b) => a - b));
  return { low: axes.map((values) => values[trim]), high: axes.map((values) => values[values.length - 1 - trim]) };
};

test("an object on a table is framed without the far background", () => {
  const { cameras, object, table, background, mustContain, mustStayWithin } = fixture.tableObject;
  const views = Array.from({ length: cameras.count }, (_, index) => {
    const angle = (2 * Math.PI * index) / cameras.count;
    const centre = [cameras.ringRadius * Math.cos(angle), cameras.height, cameras.ringRadius * Math.sin(angle)];
    return { centre, axis: unit(cameras.target.map((value, k) => value - centre[k])), halfTangent: cameras.halfTangent };
  });
  const points: Point[] = [];
  for (const a of steps(-object.halfWidth, object.halfWidth, object.step)) {
    for (const b of steps(0, object.height, object.step)) points.push([a, b, -object.halfWidth], [a, b, object.halfWidth], [-object.halfWidth, b, a], [object.halfWidth, b, a]);
  }
  for (const x of steps(-table.halfWidth, table.halfWidth, table.step)) for (const z of steps(-table.halfWidth, table.halfWidth, table.step)) points.push([x, 0, z]);
  for (let index = 0; index < background.count; index++) {
    const height = 1 - (2 * (index + 0.5)) / background.count, around = Math.sqrt(1 - height * height), angle = index * 2.399963229728653;
    points.push([background.radius * around * Math.cos(angle), background.radius * height, background.radius * around * Math.sin(angle)]);
  }
  const box = region(points, views);
  for (let axis = 0; axis < 3; axis++) {
    expect(box.low[axis]).toBeLessThanOrEqual(mustContain.low[axis]);
    expect(box.high[axis]).toBeGreaterThanOrEqual(mustContain.high[axis]);
    expect(Math.max(-box.low[axis], box.high[axis])).toBeLessThanOrEqual(mustStayWithin);
  }
});

test("a facade with parallel viewing axes is framed whole", () => {
  const { cameras, wall, minimumExtent } = fixture.facade;
  const views = Array.from({ length: cameras.count }, (_, index) => ({ centre: [-cameras.halfSpan + (2 * cameras.halfSpan * index) / (cameras.count - 1), 1.5, -cameras.distance], axis: [0, 0, 1], halfTangent: cameras.halfTangent }));
  const points = steps(-wall.halfWidth, wall.halfWidth, wall.step).flatMap((x) => steps(0, wall.height, wall.step).map((y) => [x, y, 0]));
  const box = region(points, views);
  expect(box.high[0] - box.low[0]).toBeGreaterThanOrEqual(minimumExtent[0]);
  expect(box.high[1] - box.low[1]).toBeGreaterThanOrEqual(minimumExtent[1]);
});
