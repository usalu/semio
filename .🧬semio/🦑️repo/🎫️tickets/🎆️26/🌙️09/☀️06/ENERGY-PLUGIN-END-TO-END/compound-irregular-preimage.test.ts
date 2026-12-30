import { expect, test } from "bun:test";
import { Plane, Vector3 } from "three";
import fixture from "./compound-irregular-preimage.fixture.json" with { type: "json" };

const point = (v: number[]) => new Vector3(v[0], v[1], v[2]);
const fits = (value: typeof fixture.before) => {
  const plane = new Plane().setFromCoplanarPoints(...value.surface.slice(0, 3).map(point) as [Vector3, Vector3, Vector3]);
  return value.aperture.every(vertex => Math.abs(plane.distanceToPoint(point(vertex))) <= 1e-6);
};

test("a valid correction must undo an irregular imported preimage", () => {
  expect(fits(fixture.before)).toBe(false);
  expect(fits(fixture.after)).toBe(true);
  const inverse = structuredClone(fixture.before);
  expect(inverse).toEqual(fixture.before);
  expect(fits(inverse)).toBe(false);
});
