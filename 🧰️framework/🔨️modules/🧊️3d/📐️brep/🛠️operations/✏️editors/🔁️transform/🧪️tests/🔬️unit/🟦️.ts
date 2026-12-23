import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import fixture from "../🧫️fixtures/non-uniform-scale/🔣️.json";

test("manifold-3d reproduces the volume of every non-uniform scale", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  for (const row of fixture.cases) {
    const source = wasm.Manifold.cylinder(row.height, row.radius, row.radius, fixture.circularSegments);
    const scaled = source.scale(row.factors as [number, number, number]);
    try {
      expect(Math.abs(scaled.volume() - row.volume)).toBeLessThan(fixture.tolerance * row.volume);
    } finally {
      scaled.delete();
      source.delete();
    }
  }
}, 60000);
