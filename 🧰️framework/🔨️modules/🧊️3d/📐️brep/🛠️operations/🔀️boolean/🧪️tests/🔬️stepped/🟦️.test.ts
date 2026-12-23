/** 🧮️ Third-party `manifold-3d` oracle of `🧫️fixtures/booleans-stepped`: every case under every variant has the fixture's
 *  analytic volume and area. The Rust laws of the engine read the same file. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import fixture from "../🧫️fixtures/booleans-stepped/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;

type Variant = (typeof fixture.variants)[number];

const build = (shape: any, { scale, offset }: Variant) => {
  const at = shape.at.map((value: number, axis: number) => value * scale + offset[axis]!) as [number, number, number];
  if (shape.kind === "box") return Manifold.cube(shape.size.map((value: number) => value * scale) as [number, number, number]).translate(at);
  if (shape.kind === "sphere") return Manifold.sphere(shape.radius * scale, fixture.circularSegments).translate(at);
  const along = Manifold.cylinder(shape.height * scale, shape.radius * scale, shape.radius * scale, fixture.circularSegments);
  return (shape.axis === "x" ? along.rotate([0, 90, 0]) : along).translate(at);
};

const value = (term: { one: number; pi: number }) => term.one + term.pi * Math.PI;

for (const variant of fixture.variants) {
  test(`manifold-3d reproduces the stepped boolean fixture: ${variant.id}`, () => {
    for (const row of fixture.cases) {
      let result = build(row.start, variant);
      for (const step of row.steps) {
        const tool = build(step.tool, variant);
        result = step.op === "fuse" ? result.add(tool) : step.op === "cut" ? result.subtract(tool) : result.intersect(tool);
      }
      const tolerance = row.planar ? variant.planarTolerance : fixture.tolerance.curved;
      for (const [what, got, want] of [["volume", result.volume(), value(row.volume) * variant.scale ** 3], ["area", result.surfaceArea(), value(row.area) * variant.scale ** 2]] as const) {
        expect([row.id, what, Math.abs(got / want - 1) <= tolerance, got]).toEqual([row.id, what, true, got]);
      }
    }
  }, 600000);
}
