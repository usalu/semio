import { expect, test } from "bun:test";
import { Plane, Vector3 } from "three";
import data from "./compound-irregular-preimage.fixture.json";

const onHost = (host: number[][], ring: number[][]) => {
  const point = (p: number[]) => new Vector3(p[0], p[1], p[2]);
  const plane = new Plane().setFromCoplanarPoints(point(host[0]!), point(host[1]!), point(host[2]!));
  return ring.length === 0 || (ring.length >= 3 && ring.every(p => Math.abs(plane.distanceToPoint(point(p))) <= 1e-6));
};

test("exact inverse requires the original and candidate hosted groups to be admissible", () => {
  expect(onHost(data.before.surface, data.before.aperture)).toBe(false);
  expect(onHost(data.after.surface, data.after.aperture)).toBe(true);
  const old = structuredClone(data.before);
  const corrected = {...old, aperture: old.aperture.map(([x, , z]) => [x!, 0, z!])};
  expect(onHost(corrected.surface, corrected.aperture)).toBe(true);
  expect(onHost(data.after.surface, data.after.aperture) && onHost(corrected.surface, corrected.aperture)).toBe(true);
  expect(onHost(corrected.surface, corrected.aperture) && onHost(data.after.surface, data.after.aperture)).toBe(true);
  expect(onHost(data.before.surface, data.before.aperture) && onHost(data.after.surface, data.after.aperture)).toBe(false);
});
