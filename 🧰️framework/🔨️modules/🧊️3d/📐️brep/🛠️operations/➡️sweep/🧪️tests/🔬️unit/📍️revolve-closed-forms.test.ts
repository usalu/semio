/** 🧮️ Third-party `manifold-3d` oracle for the closed-form revolve fixture the Rust kernel is asserted against: the same
 *  profiles, sampled densely and revolved as meshes, must reproduce every volume and area. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import fixture from "../🧫️fixtures/revolve-closed-forms/🔣️.json";

type Segment = { line?: number[][]; arc?: { center: number[]; radius: number; from: number; sweep: number } };

const wasm = await loadManifold();
wasm.setup();
const { CrossSection } = wasm;

/** 🧮️ The outline as a counter-clockwise polygon in `(radius, height)`. */
function polygon(outline: Segment[]): [number, number][] {
  const points = outline.flatMap(({ line, arc }): [number, number][] => {
    if (line) return [[line[0][0], line[0][1]]];
    const { center, radius, from, sweep } = arc!;
    return Array.from({ length: 512 }, (_, step) => {
      const angle = ((from + (sweep * step) / 512) * Math.PI) / 180;
      return [Math.max(0, center[0] + radius * Math.cos(angle)), center[1] + radius * Math.sin(angle)];
    });
  });
  const doubled = points.reduce((sum, [x, y], at) => {
    const [u, v] = points[(at + 1) % points.length];
    return sum + x * v - u * y;
  }, 0);
  return doubled < 0 ? points.reverse() : points;
}

test("Manifold reproduces every closed-form revolve volume and area", () => {
  for (const { id, outline, angleDegrees, volume, area } of fixture.cases) {
    const profile = CrossSection.ofPolygons([polygon(outline as Segment[])]);
    const solid = profile.revolve(768, Math.abs(angleDegrees));
    expect(Math.abs(solid.volume() / volume - 1), id).toBeLessThan(0.0005);
    expect(Math.abs(solid.surfaceArea() / area - 1), id).toBeLessThan(0.0005);
    solid.delete();
    profile.delete();
  }
});
