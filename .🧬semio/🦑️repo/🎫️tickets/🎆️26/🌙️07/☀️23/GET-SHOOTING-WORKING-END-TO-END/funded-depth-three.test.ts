import { expect, test } from "bun:test";
import * as THREE from "three";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/📏️depth/🔣️.json";

test("Three.js independently intersects the shared projected-depth samples", () => {
  const triangle = fixture.triangle.map(point => new THREE.Vector3().fromArray(point));
  for (const sample of fixture.cases) {
    const ray = new THREE.Ray(new THREE.Vector3(sample.sample[0], sample.sample[1], -2), new THREE.Vector3(0, 0, 1));
    const hit = ray.intersectTriangle(triangle[0], triangle[1], triangle[2], false, new THREE.Vector3());
    expect(hit === null).toBe(sample.depth === null);
    if (hit && sample.depth !== null) expect(hit.z).toBeCloseTo(sample.depth, 12);
    expect(hit !== null && sample.sample[2] - hit.z > 1e-8).toBe(sample.hidden);
  }
});
