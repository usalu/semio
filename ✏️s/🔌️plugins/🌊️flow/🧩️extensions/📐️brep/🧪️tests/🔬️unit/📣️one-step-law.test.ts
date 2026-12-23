import { expect, test } from "bun:test";
import { EllipseCurve, Vector3 } from "three";
import fixture from "./🔣️one-step-law.json";

const distance = (points: number[][]) => points.slice(1).reduce((sum, point, index) => sum + new Vector3().fromArray(point).distanceTo(new Vector3().fromArray(points[index]!)), 0);

test("Three reproduces the lengths and repairs of the one-step law", () => {
  for (const row of fixture.cases) {
    if (row.length === undefined) continue;
    const inputs = row.inputs as { points?: number[][]; radius?: number; sides?: number };
    if (row.operator === "brep.curve.helix") {
      expect(new EllipseCurve(0, 0, inputs.radius!, inputs.radius!).getLength()).toBeCloseTo(row.length, 3);
    } else if (row.operator === "brep.curve.polygon") {
      const corners = Array.from({ length: inputs.sides! + 1 }, (_, index) => new Vector3().setFromCylindricalCoords(inputs.radius!, (index / inputs.sides!) * Math.PI * 2, 0).toArray());
      expect(distance(corners)).toBeCloseTo(row.length, 10);
    } else {
      const corners = inputs.points!.filter((point, index) => index === 0 || distance([inputs.points![index - 1]!, point]) > 1e-7);
      expect(distance(corners)).toBeCloseTo(row.length, 10);
    }
  }
});
