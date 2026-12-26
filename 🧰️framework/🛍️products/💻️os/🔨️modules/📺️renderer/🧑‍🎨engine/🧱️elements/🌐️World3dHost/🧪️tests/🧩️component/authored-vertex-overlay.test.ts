/** 🎯️ The shared 3D host reads positions only for authored vertices with a visible overlay. */
import { expect, test } from "bun:test";
import { BufferGeometry, Vector3 } from "three";
import { buildVertexOverlayGeometry } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import fixture from "./authored-vertex-overlay.json";

for (const row of fixture.cases) {
  test(`vertex overlay positions for [${row.requested.join(", ")}]`, () => {
    const requested = new Set(row.requested);
    const points = fixture.vertexIds.flatMap((id, index) => {
      if (id === 0xffff_ffff || !requested.has(id) || fixture.vertexIds.indexOf(id) !== index) return [];
      return [new Vector3(fixture.positions[index * 3], fixture.positions[index * 3 + 1], fixture.positions[index * 3 + 2])];
    });
    let reads = 0;
    const positions = new Proxy(fixture.positions, {
      get(values, key, receiver) {
        if (typeof key === "string" && /^\d+$/.test(key)) reads++;
        return Reflect.get(values, key, receiver);
      },
    });
    const overlay = buildVertexOverlayGeometry({ positions, vertexIds: fixture.vertexIds, indices: [], normals: [] }, requested);
    const oracle = new BufferGeometry().setFromPoints(points);
    try {
      expect(Array.from(oracle.getAttribute("position").array)).toEqual(row.coordinates);
      expect(overlay ? Array.from(overlay.getAttribute("position").array) : []).toEqual(row.coordinates);
      expect(reads).toBe(row.reads);
    } finally {
      overlay?.dispose();
      oracle.dispose();
    }
  });
}
