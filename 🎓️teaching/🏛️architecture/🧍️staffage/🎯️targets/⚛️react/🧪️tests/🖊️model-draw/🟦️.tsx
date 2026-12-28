/** 🌐️ Screen-to-ground drawing uses the same camera rays as independent Three.js plane intersection. */
import { describe, expect, it } from "vitest";
import { Plane, Ray, Vector3 } from "three";
import { cameraOf, rayOf } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import { groundAtClient } from "../../🔨️modules/🧪️playground/🧊️model/🛤️route/🟦️.ts";

describe("3D draw ground projection", () => {
  it.each(["perspective", "axonometric", "plan"] as const)("matches independent rays for %s", (preset) => {
    const camera = cameraOf(preset), rect = { left: 80, top: 135, width: 900, height: 600 };
    for (const [px, py] of [[530, 435], [620, 480], [350, 370]]) {
      const ray = rayOf(camera, rect.width / rect.height, 2 * (px - rect.left) / rect.width - 1, 1 - 2 * (py - rect.top) / rect.height);
      const independent = new Ray(new Vector3(...ray.origin), new Vector3(...ray.direction)).intersectPlane(new Plane(new Vector3(0, 1, 0), 0), new Vector3());
      const actual = groundAtClient(camera, rect, px, py);
      expect(actual === null).toBe(independent === null);
      if (actual && independent) { expect(actual.xM).toBeCloseTo(independent.z, 5); expect(actual.zM).toBeCloseTo(independent.x, 5); }
    }
  });
  it("rejects a zero-size viewport and a horizontal camera ray", () => {
    expect(groundAtClient(cameraOf("plan"), { left: 0, top: 0, width: 0, height: 1 }, 0, 0)).toBeNull();
    expect(groundAtClient(cameraOf("front"), { left: 0, top: 0, width: 100, height: 100 }, 50, 50)).toBeNull();
  });
});
