/** 🔄️ The mirror and quarter-turn fixtures, asserted on the TypeScript twin and cross-checked with Three.js. */
import { expect, test } from "bun:test";
import { Matrix3, Vector2 } from "three";
import fixture from "./🧫️fixtures/🔣️.json";
import { drawingTransformToMatrix } from "../../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import { compose, orientation, reorient, type Matrix, type Orientation } from "../🟦️.ts";

const bounds = fixture.bounds as [number, number, number, number];
const centre = [bounds[0] + bounds[2] / 2, bounds[1] + bounds[3] / 2] as const;

const independent = (operation: Orientation): Matrix3 => {
  const turn = new Matrix3();
  if (operation === "flipHorizontal") turn.makeScale(-1, 1);
  else if (operation === "flipVertical") turn.makeScale(1, -1);
  else turn.makeRotation(operation === "rotateRight90" ? Math.PI / 2 : -Math.PI / 2);
  return new Matrix3().makeTranslation(...centre).multiply(turn).multiply(new Matrix3().makeTranslation(-centre[0], -centre[1]));
};

const three = ([a, b, c, d, e, f]: Matrix): Matrix3 => new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);

const close = (actual: Vector2, expected: Vector2): void => {
  expect(actual.distanceTo(expected)).toBeLessThan(fixture.tolerance);
};

test("the bounds corner moves where the fixture says", () => {
  for (const operation of fixture.operations as Orientation[]) {
    const [a, b, c, d, e, f] = orientation(operation, bounds);
    expect([a * bounds[0] + c * bounds[1] + e, b * bounds[0] + d * bounds[1] + f]).toEqual(fixture.corner[operation]);
  }
});

test("every reoriented layer matches Three.js in world coordinates", () => {
  for (const operation of fixture.operations as Orientation[]) {
    for (const item of fixture.items) {
      const parent = item.parent as Matrix;
      const local = reorient(item.transform, parent, orientation(operation, bounds))!;
      const before = three(compose(parent, drawingTransformToMatrix(item.transform)));
      const after = three(compose(parent, drawingTransformToMatrix(local)));
      for (const [x, y] of fixture.points) {
        const point = new Vector2(x!, y!);
        close(point.clone().applyMatrix3(after), point.clone().applyMatrix3(before).applyMatrix3(independent(operation)));
      }
    }
  }
});

test("a singular ancestor refuses the turn", () => {
  expect(reorient(fixture.items[0]!.transform, [1, 1, 1, 1, 0, 0], orientation("rotateRight90", bounds))).toBeNull();
});
