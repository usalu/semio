import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import fixture from "../🧫️fixtures/ground-pairs/🔣️.json";

type Spec = { kind: string; min?: number[]; size?: number[]; base?: number[]; centre?: number[]; radius?: number; height?: number; turnDegrees?: number; major?: number; minor?: number };
type Vec = [number, number, number];

test("manifold-3d reproduces the volumes of every pair on the ground plane", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  const { Manifold, CrossSection } = wasm;
  const segments = fixture.circularSegments;
  const build = (spec: Spec) => {
    if (spec.kind === "box") return Manifold.cube(spec.size as Vec).translate(spec.min as Vec);
    if (spec.kind === "cylinder") return Manifold.cylinder(spec.height!, spec.radius!, spec.radius!, segments).translate(spec.base as Vec);
    if (spec.kind === "cone") return Manifold.cylinder(spec.height!, spec.radius!, 0, segments).translate(spec.base as Vec);
    if (spec.kind === "sphere") return Manifold.sphere(spec.radius!, segments).rotate([0, 0, spec.turnDegrees!]).translate(spec.centre as Vec);
    return Manifold.revolve(CrossSection.circle(spec.minor!, segments).translate([spec.major!, 0]), segments).translate(spec.centre as Vec);
  };
  for (const row of fixture.cases) {
    const a = build(row.a);
    const b = build(row.b);
    const results = { fuse: a.add(b), cut: a.subtract(b), intersect: a.intersect(b) };
    try {
      for (const operation of ["fuse", "cut", "intersect"] as const) {
        const want = row[operation]?.volume ?? 0;
        const got = results[operation].volume();
        expect([row.id, operation, Math.abs(got - want) <= fixture.tolerance.relative * a.volume()]).toEqual([row.id, operation, true]);
      }
    } finally {
      for (const solid of [a, b, ...Object.values(results)]) solid.delete();
    }
  }
}, 120000);
