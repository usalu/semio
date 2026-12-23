/** 🔗️ Manifold oracle for the tangent-chain law: https://github.com/elalish/manifold */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🔗️tangent-chain/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;
type Vec3 = [number, number, number];
const SEGMENTS = 256;
const [width, depth, height] = law.box as Vec3;
const { corner, amount } = law;

/** 📐️ The convex hull of one (inset, height) profile carried around the rounded rectangle. */
function volume(profile: [number, number][]): number {
  const centers = [[width - corner, depth - corner], [corner, depth - corner], [corner, corner], [width - corner, corner]];
  const points = centers.flatMap(([x, y], quarter) =>
    Array.from({ length: SEGMENTS + 1 }, (_, i) => (Math.PI / 2) * (quarter + i / SEGMENTS)).flatMap((angle) =>
      profile.map(([inset, z]): Vec3 => [x! + (corner - inset) * Math.cos(angle), y! + (corner - inset) * Math.sin(angle), z]),
    ),
  );
  const solid = Manifold.hull(points);
  const result = solid.volume();
  solid.delete();
  return result;
}

test("the rounded top chain has the recorded volume", () => {
  const arc = Array.from({ length: 65 }, (_, i): [number, number] => {
    const t = (Math.PI / 2) * (i / 64);
    return [amount * (1 - Math.cos(t)), height - amount + amount * Math.sin(t)];
  });
  expect(volume([[0, 0], ...arc])).toBeCloseTo(law.fillet.volume, 2);
});

test("the chamfered top chain has the recorded volume", () => {
  expect(volume([[0, 0], [0, height - amount], [amount, height]])).toBeCloseTo(law.chamfer.volume, 2);
});
