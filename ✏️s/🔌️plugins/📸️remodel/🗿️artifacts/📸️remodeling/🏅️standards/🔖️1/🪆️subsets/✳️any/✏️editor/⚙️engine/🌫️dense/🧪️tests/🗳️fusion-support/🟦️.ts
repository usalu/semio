/** 🗳️ The fusion-support fixture ray cast with three.js: the fin is contradicted by the other views, the surface two views saw is seen by exactly one further view and contradicted by none. */
import { expect, test } from "bun:test";
import { DoubleSide, Mesh, MeshBasicMaterial, PlaneGeometry, Raycaster, Vector3 } from "three";
import fixture from "../🧫️fixtures/🗳️fusion-support.json";

const meshes = fixture.surfaces.map((surface) => {
  const mesh = new Mesh(new PlaneGeometry(surface.x[1] - surface.x[0], surface.y[1] - surface.y[0]), new MeshBasicMaterial({ side: DoubleSide }));
  mesh.position.set((surface.x[0] + surface.x[1]) / 2, (surface.y[0] + surface.y[1]) / 2, surface.z);
  mesh.updateMatrixWorld();
  mesh.name = surface.name;
  return mesh;
});

const cast = (view: number, column: number, row: number) => {
  const origin = new Vector3(fixture.cameraCentresX[view], 0, 0);
  const half = fixture.imageSize / 2;
  const direction = new Vector3((column - half) / fixture.focalPx, (row - half) / fixture.focalPx, 1).normalize();
  return new Raycaster(origin, direction).intersectObjects(meshes.filter((_, index) => fixture.surfaces[index].views.includes(view)), false)[0];
};

test("three.js sees the support and the contradictions the fixture expects", () => {
  const counts = { object: 0, seenByTwo: 0 };
  let finPixels = 0;
  for (const view of fixture.cameraCentresX.keys()) {
    for (let row = 0; row < fixture.imageSize; row++) {
      for (let column = 0; column < fixture.imageSize; column++) {
        const hit = cast(view, column, row);
        if (!hit) continue;
        const further = fixture.cameraCentresX.map((centre, other) => {
          if (other === view) return "none";
          const half = fixture.imageSize / 2;
          const u = Math.round(((hit.point.x - centre) / hit.point.z) * fixture.focalPx + half);
          const v = Math.round((hit.point.y / hit.point.z) * fixture.focalPx + half);
          if (u < 0 || v < 0 || u >= fixture.imageSize || v >= fixture.imageSize) return "none";
          const seen = cast(other, u, v);
          if (!seen) return "none";
          const difference = (seen.point.z - hit.point.z) / seen.point.z;
          return Math.abs(difference) <= fixture.fusion.maxRelativeDepthDiff ? "agrees" : difference > 2 * fixture.fusion.maxRelativeDepthDiff ? "through" : "none";
        });
        const agreeing = further.filter((value) => value === "agrees").length;
        const through = further.filter((value) => value === "through").length;
        if (hit.object.name === "fin" && hit.point.x > fixture.expected.finBeyondX) {
          finPixels++;
          expect(through).toBeGreaterThanOrEqual(fixture.expected.finViolationsAtLeast);
          expect(through).toBeGreaterThan(agreeing);
        }
        if (hit.object.name === "seenByTwo" && agreeing === 1 && through === 0) counts.seenByTwo++;
        if (hit.object.name === "object" && agreeing >= 1) counts.object++;
      }
    }
  }
  expect(finPixels).toBeGreaterThan(50);
  expect(counts.object).toBeGreaterThanOrEqual(fixture.expected.minimumObjectPoints);
  expect(counts.seenByTwo).toBeGreaterThanOrEqual(fixture.expected.minimumSeenByTwoPoints);
});
