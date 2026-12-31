import { expect, test } from "bun:test";
import { CylinderGeometry, BufferAttribute, type BufferGeometry } from "three";
import fixture from "./cases.json";
import { verifyCylinderGeometry } from "./🟦️.ts";
import type { CylinderBand } from "../../../../../🎬️scene/📐️math/🧊️brep/🪈️cylinder/🟦️.ts";

const band = fixture as unknown as CylinderBand;
const check = (geometry: BufferGeometry) => { const task = verifyCylinderGeometry(geometry, band); let step = task.next(); while (!step.done) step = task.next(); return step.value; };
const make = () => new CylinderGeometry(fixture.radius, fixture.radius, fixture.upper - fixture.lower, fixture.segments).rotateX(Math.PI / 2);

test("verifies indexed and non-indexed closed cylinders", () => { const geometry = make(); const nonIndexed = geometry.toNonIndexed(); expect(check(geometry)).toBe(true); expect(check(nonIndexed)).toBe(true); geometry.dispose(); nonIndexed.dispose(); });
test("rejects open, reversed, incomplete and inconsistent cylinders", () => {
  const open = new CylinderGeometry(1, 1, 4, 16, 1, true).rotateX(Math.PI / 2);
  expect(check(open)).toBe(false);
  const openNonIndexed = open.toNonIndexed(); expect(check(openNonIndexed)).toBe(false); openNonIndexed.dispose();
  const clipped = make(); clipped.setDrawRange(3, Infinity); expect(check(clipped)).toBe(false);
  const reversed = make(); const index = reversed.getIndex()!; const a = index.getX(0); index.setX(0, index.getX(1)); index.setX(1, a); expect(check(reversed)).toBe(false);
  const altered = make(); const position = altered.getAttribute("position") as BufferAttribute; position.setX(0, position.getX(0) + 0.1); expect(check(altered)).toBe(false);
  for (const geometry of [open, clipped, reversed, altered]) geometry.dispose();
});

test("yields before inspection and can be cancelled", () => {
  const geometry = make();
  const task = verifyCylinderGeometry(geometry, band);
  expect(task.next().done).toBe(false);
  expect(task.return(false).done).toBe(true);
  geometry.dispose();
});
