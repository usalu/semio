/** 🧪️ Checks the brush ring against the shared fixture and against three.js ray casts onto the same triangles. */
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import fixture from "../../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🖌️brush/⭕️outline/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { terrainBrushOutline } from "../⭕️outline.ts";


describe("terrain brush outline", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions), 3));
  geometry.setIndex(fixture.indices);
  const surface = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));

  for (const sample of fixture.cases) {
    it(sample.name, () => {
      const lines = terrainBrushOutline(fixture.positions, fixture.indices, fixture.dimensions, sample.sample, sample.radius);
      expect(lines.map((line) => line.length)).toEqual(sample.lineLengths);
      for (const probe of sample.probes) probe.position.forEach((value: number, axis: number) => expect(lines[probe.line]![probe.point]![axis]).toBeCloseTo(value, 4));
      for (const [x, y, z] of lines.flat()) {
        const inward = (value: number) => Math.min(20 - 1e-6, Math.max(1e-6, value));
        const [hit] = new Raycaster(new Vector3(inward(x), inward(y), 1000), new Vector3(0, 0, -1)).intersectObject(surface);
        expect(hit!.point.z).toBeCloseTo(z, 4);
      }
    });
  }

  it("breaks the ring over a face that is missing", () => {
    const lines = terrainBrushOutline(fixture.positions, fixture.indices.slice(3), fixture.dimensions, [1, 1], 0);
    expect(lines.flat().length).toBeLessThan(65);
    expect(lines.length).toBeGreaterThan(0);
  });
});
