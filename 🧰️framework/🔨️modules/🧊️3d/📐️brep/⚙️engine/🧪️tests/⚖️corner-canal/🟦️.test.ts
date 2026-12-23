/** 🫧️ Dense-mesh Manifold oracle for the canal corner: https://github.com/elalish/manifold */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🧭️corner-radii/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;
type Vec3 = [number, number, number];

/** 📐️ The box as the opening by the smaller ball of the body the two larger cylinders leave: its core dilated by that ball. */
function volume([large, small]: [number, number], [u, v, w]: Vec3, sections: number, segments: number): number {
  const sphere = Array.from({ length: segments + 1 }, (_, i) => -Math.PI / 2 + (Math.PI * i) / segments).flatMap((latitude) =>
    Array.from({ length: 2 * segments }, (_, j): Vec3 => {
      const longitude = (Math.PI * j) / segments;
      return [Math.cos(latitude) * Math.cos(longitude), Math.cos(latitude) * Math.sin(longitude), Math.sin(latitude)];
    }),
  );
  const inset = large - small;
  const beyond = 2 * Math.max(u, v, w);
  const core: Vec3[] = [[small, small, beyond], [beyond, small, beyond], [small, beyond, beyond], [beyond, beyond, beyond]];
  for (let i = 0; i <= sections; i++) {
    const angle = ((Math.PI / 2) * i) / sections;
    const height = large - inset * Math.sin(angle);
    const near = large - inset * Math.cos(angle);
    core.push([near, near, height], [beyond, near, height], [near, beyond, height], [beyond, beyond, height]);
  }
  const hull = Manifold.hull(core.flatMap((c) => sphere.map((s): Vec3 => [c[0] + small * s[0], c[1] + small * s[1], c[2] + small * s[2]])));
  const solid = hull.trimByPlane([-1, 0, 0], -u).trimByPlane([0, -1, 0], -v).trimByPlane([0, 0, -1], -w);
  const result = solid.volume();
  solid.delete();
  hull.delete();
  return result;
}

test("two larger radii and a smaller one have the volume of the dense mesh", () => {
  const row = law.rows.find((row) => "canal" in row)!;
  const [width, depth, height] = law.box as Vec3;
  const [large, small] = row.radii as Vec3;
  const measured = volume([large, small], [width, height, depth], 64, 32);
  expect(Math.abs(measured - row.volume) / row.volume).toBeLessThan(3e-4);
});
