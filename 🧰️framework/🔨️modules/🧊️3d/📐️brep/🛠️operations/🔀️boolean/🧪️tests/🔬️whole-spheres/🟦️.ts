import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import fixture from "../🧫️fixtures/whole-spheres/🔣️.json";

type Vec = [number, number, number];
type Ball = { radius: number; centre: number[]; turnDegrees: number[] };

test("manifold-3d reproduces every combination of two whole spheres", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  const scale = (4 / 3) * Math.PI;
  for (const row of fixture.cases) {
    const ball = (spec: Ball) => wasm.Manifold.sphere(spec.radius, fixture.circularSegments).rotate(spec.turnDegrees as Vec).translate(spec.centre as Vec);
    const a = ball(row.a);
    const b = ball(row.b);
    const results = { fuse: a.add(b), cut: a.subtract(b), intersect: a.intersect(b) };
    try {
      for (const operation of ["fuse", "cut", "intersect"] as const) {
        const want = row[operation];
        const got = results[operation].volume();
        const limit = fixture.tolerance.relative * (want?.volume ?? scale * row.a.radius ** 3);
        expect([row.id, operation, Math.abs(got - (want?.volume ?? 0)) <= limit]).toEqual([row.id, operation, true]);
        if (want && !row.id.startsWith("coincident")) {
          const area = results[operation].surfaceArea();
          expect([row.id, operation, "area", Math.abs(area - want.area) <= fixture.tolerance.relative * want.area]).toEqual([row.id, operation, "area", true]);
        }
      }
    } finally {
      for (const solid of [a, b, ...Object.values(results)]) solid.delete();
    }
  }
}, 120000);
