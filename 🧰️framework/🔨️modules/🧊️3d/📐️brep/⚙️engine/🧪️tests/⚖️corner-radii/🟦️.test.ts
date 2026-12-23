/** 🧭️ Closed form and Manifold oracle for the corner-radii law: https://github.com/elalish/manifold */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🧭️corner-radii/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;
type Vec3 = [number, number, number];
const [width, depth, height] = law.box as Vec3;

const sphere = (segments: number): Vec3[] =>
  Array.from({ length: segments + 1 }, (_, i) => -Math.PI / 2 + (Math.PI * i) / segments).flatMap((latitude) =>
    Array.from({ length: 2 * segments }, (_, j): Vec3 => {
      const longitude = (Math.PI * j) / segments;
      return [Math.cos(latitude) * Math.cos(longitude), Math.cos(latitude) * Math.sin(longitude), Math.sin(latitude)];
    }),
  );

/** 📐️ The box as the hull of the balls along the chain around the upright blend of radius `large`, cut back to the box. */
function volume(x: number, y: number, large: number): number {
  const unit = sphere(64);
  const points: Vec3[] = [];
  const ball = (center: Vec3, radius: number) => points.push(...unit.map((u): Vec3 => [center[0] + radius * u[0], center[1] + radius * u[1], center[2] + radius * u[2]]));
  for (let i = 0; i <= 160; i++) {
    const t = i / 160;
    const angle = (t * Math.PI) / 2;
    const radius = x + (y - x) * t * t * (3 - 2 * t);
    ball([large - (large - radius) * Math.sin(angle), large - (large - radius) * Math.cos(angle), height - radius], radius);
  }
  ball([width + 2, x, height - x], x);
  ball([y, depth + 2, height - y], y);
  for (let i = 0; i <= 256; i++) {
    const angle = ((i / 256) * Math.PI) / 2;
    points.push([large - large * Math.sin(angle), large - large * Math.cos(angle), 0]);
  }
  points.push([width, 0, 0], [width, depth, 0], [0, depth, 0], [width, depth, height]);
  const hull = Manifold.hull(points);
  const solid = hull.trimByPlane([-1, 0, 0], -width).trimByPlane([0, -1, 0], -depth).trimByPlane([0, 0, -1], -height).trimByPlane([0, 0, 1], 0);
  const result = solid.volume();
  solid.delete();
  hull.delete();
  return result;
}

test("two equal radii and a larger one have the closed volume", () => {
  const row = law.rows[0]!;
  const [r, , large] = row.radii as Vec3;
  const section = r * r * (1 - Math.PI / 4);
  const centroid = (r * (5 / 6 - Math.PI / 4)) / (1 - Math.PI / 4);
  const path = width - large + (depth - large) + (Math.PI / 2) * (large - centroid);
  expect(width * depth * height - (1 - Math.PI / 4) * large * large * height - section * path).toBeCloseTo(row.volume, 5);
});

test("the recorded volumes agree with the hull of the rolling balls", () => {
  for (const row of law.rows.filter((row) => !("canal" in row) && !("compound" in row))) {
    const [x, y, large] = ((row as { built?: number[] }).built ?? row.radii) as Vec3;
    expect(Math.abs(volume(x, y, large) - row.volume) / row.volume).toBeLessThan(2e-4);
  }
});
