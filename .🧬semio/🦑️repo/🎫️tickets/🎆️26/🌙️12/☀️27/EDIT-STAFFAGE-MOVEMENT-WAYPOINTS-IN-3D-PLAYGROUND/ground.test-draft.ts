/** 🌐️ Ground intersection agrees with independent Three.js ray/plane geometry. */
import { describe, expect, it } from "vitest";
import { Plane, Ray, Vector3 } from "three";
import { cameraOf, rayOf } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import { groundPoint } from "../../🔨️modules/🧪️playground/🧊️model/🛤️route/🟦️.ts";

describe("3D ground picking", () => {
  it.each(["perspective", "axonometric", "plan"] as const)("matches Three.js in %s", (preset) => {
    const camera = cameraOf(preset);
    for (const [x, y] of [[0, 0], [0.2, 0.1], [-0.3, -0.2]]) {
      const ray = rayOf(camera, 1.5, x, y);
      const independent = new Ray(new Vector3(...ray.origin), new Vector3(...ray.direction)).intersectPlane(new Plane(new Vector3(0, 1, 0), 0), new Vector3());
      const point = groundPoint(ray);
      expect(point === null).toBe(independent === null);
      if (point && independent) { expect(point.xM).toBeCloseTo(independent.z, 5); expect(point.zM).toBeCloseTo(independent.x, 5); }
    }
  });
  it("rejects parallel and away-pointing rays", () => {
    expect(groundPoint({ origin: [0, 1, 0], direction: [1, 0, 0] })).toBeNull();
    expect(groundPoint({ origin: [0, 1, 0], direction: [0, 1, 0] })).toBeNull();
  });
});
