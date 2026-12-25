/** 📦️ A box preview draws the twelve real edges of the shared unit box, placed as three.js composes its transform. */
import { describe, expect, it } from "vitest";
import { BoxGeometry, EdgesGeometry, Euler, Matrix4, Quaternion, Vector3 } from "three";
import fixture from "../🧫️fixtures/📦️preview-box.json";
import { world3dPreviewBoxTransform, world3dPreviewUnitBox } from "../../🎯️marquee-and-bridges/🟦️.tsx";

type Case = { readonly name: string; readonly cornerA: [number, number, number]; readonly cornerB: [number, number, number]; readonly height?: number; readonly yaw?: number; readonly low: number[]; readonly high: number[] };

describe("box preview", () => {
  it("shares one unit box whose outline has no face diagonal", () => {
    const { box, edges } = world3dPreviewUnitBox();
    expect(world3dPreviewUnitBox().box).toBe(box);
    const points = edges.getAttribute("position");
    expect(points.count).toBe(new EdgesGeometry(new BoxGeometry(1, 1, 1)).getAttribute("position").count);
    expect(points.count).toBe(24);
    for (let index = 0; index < points.count; index += 2) {
      const changed = [0, 1, 2].filter((axis) => points.getComponent(index, axis) !== points.getComponent(index + 1, axis));
      expect(changed).toHaveLength(1);
    }
  });

  for (const row of fixture.cases as Case[]) {
    it(`places ${row.name}`, () => {
      const { position, size, rotation } = world3dPreviewBoxTransform(row);
      const matrix = new Matrix4().compose(new Vector3(...position), new Quaternion().setFromEuler(new Euler(...rotation)), new Vector3(...size));
      const corners = [-0.5, 0.5].flatMap((x) => [-0.5, 0.5].flatMap((y) => [-0.5, 0.5].map((z) => new Vector3(x, y, z).applyMatrix4(matrix))));
      for (const axis of [0, 1, 2]) {
        expect(Math.min(...corners.map((corner) => corner.getComponent(axis)))).toBeCloseTo(row.low[axis]!, 9);
        expect(Math.max(...corners.map((corner) => corner.getComponent(axis)))).toBeCloseTo(row.high[axis]!, 9);
      }
    });
  }
});
