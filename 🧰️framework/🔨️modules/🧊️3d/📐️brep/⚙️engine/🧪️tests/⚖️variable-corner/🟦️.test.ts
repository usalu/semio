/** ⚪️ Manifold oracle for the variable-corner law: https://github.com/elalish/manifold */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/⚪️variable-corner/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;
type Vec3 = [number, number, number];
const SEGMENTS = 96;
const size = law.size;

const sphere = Array.from({ length: SEGMENTS + 1 }, (_, i) => -Math.PI / 2 + (Math.PI * i) / SEGMENTS).flatMap((latitude) =>
  Array.from({ length: 2 * SEGMENTS }, (_, j): Vec3 => {
    const longitude = (Math.PI * j) / SEGMENTS;
    return [Math.cos(latitude) * Math.cos(longitude), Math.cos(latitude) * Math.sin(longitude), Math.sin(latitude)];
  }),
);
const ball = (center: Vec3, radius: number): Vec3[] => sphere.map((u) => [center[0] + radius * u[0], center[1] + radius * u[1], center[2] + radius * u[2]]);

/** 📐️ The cube as the hull of the corner ball, one ball beyond the far end of each canal and the far corners, cut back to the cube. */
function volume(near: number, far: number): number {
  const slope = (far - near) / size;
  const corner = near / (1 - slope);
  const station = 1.3 * size;
  const radius = near + slope * station;
  const points: Vec3[] = [...ball([corner, corner, corner], corner), [size, size, size], [size, size, 0], [size, 0, size], [0, size, size]];
  for (let axis = 0; axis < 3; axis++) {
    const center: Vec3 = [radius, radius, radius];
    center[axis] = station;
    points.push(...ball(center, radius));
  }
  const hull = Manifold.hull(points);
  const solid = hull.trimByPlane([-1, 0, 0], -size).trimByPlane([0, -1, 0], -size).trimByPlane([0, 0, -1], -size);
  const result = solid.volume();
  solid.delete();
  hull.delete();
  return result;
}

test("three canals meeting one ball have the recorded volumes", () => {
  for (const row of law.rows.filter((row) => row.starts !== null && row.corners === undefined)) {
    const [near, far] = row.starts ? [row.radiusStart, row.radiusEnd] : [row.radiusEnd, row.radiusStart];
    expect(volume(near, far)).toBeCloseTo(row.volume, 3);
  }
});

test("mixed directions have the volume of the smaller constant radius", () => {
  for (const row of law.rows.filter((row) => row.starts === null)) {
    expect(volume(row.radiusStart, row.radiusStart)).toBeCloseTo(row.volume, 3);
  }
});

test("corner balls that do not fit leave the smaller constant radius at both corners", () => {
  for (const row of law.rows.filter((row) => row.corners !== undefined)) {
    expect(size ** 3 - row.corners! * (size ** 3 - volume(row.radiusStart, row.radiusStart))).toBeCloseTo(row.volume, 3);
  }
});
