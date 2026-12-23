import { expect, test } from "bun:test";
import { Vector3 } from "three";
import loadManifold from "manifold-3d";
import fixture from "./🔣️retained-notices.json";

const module = await loadManifold();
module.setup();

test("Three and Manifold reproduce what the retained notices report", () => {
  for (const row of fixture.cases) {
    if (row.degree !== undefined) {
      const distinct = new Set(fixture.points.map(point => new Vector3().fromArray(point).toArray().join())).size;
      expect(row.notice.params.degree).toBe(String(Math.min(row.degree, distinct - 1)));
    } else {
      const solid = module.Manifold.cube(row.box as [number, number, number]);
      expect(solid.volume()).toBeCloseTo(row.volume!, 10);
      solid.delete();
    }
  }
});
