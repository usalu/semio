/** 👥️ The group-box and placement fixtures, cross-checked against three.js matrices. */
import { expect, test } from "bun:test";
import { Box2, Matrix3, Vector2 } from "three";
import cases from "../🧫️fixtures/👥️concurrent-edits/📐️geometry.json";

const matrix = ([a, b, c, d, e, f]: readonly number[]) => new Matrix3().set(a!, c!, e!, b!, d!, f!, 0, 0, 1);
const columns = (value: Matrix3) => {
  const [a, b, , c, d, , e, f] = value.elements;
  return [a, b, c, d, e, f];
};
const close = (actual: readonly number[], expected: readonly number[], name: string) => expected.forEach((value, index) => expect(actual[index], name).toBeCloseTo(value, 9));

test("the group veil follows the transformed box of its content", () => {
  for (const row of cases.boxes) {
    const box = new Box2().setFromPoints(row.points.map(([x, y]) => new Vector2(x, y)));
    const corners = [[box.min.x, box.min.y], [box.max.x, box.min.y], [box.max.x, box.max.y], [box.min.x, box.max.y]];
    corners.forEach(([x, y], index) => close(new Vector2(x, y).applyMatrix3(matrix(row.matrix)).toArray(), row.corners[index]!, row.name));
  }
});

test("a layer landing in a group keeps its place", () => {
  for (const row of cases.placements) close(columns(matrix(row.group).invert().multiply(matrix(row.layer))), row.local, row.name);
});
