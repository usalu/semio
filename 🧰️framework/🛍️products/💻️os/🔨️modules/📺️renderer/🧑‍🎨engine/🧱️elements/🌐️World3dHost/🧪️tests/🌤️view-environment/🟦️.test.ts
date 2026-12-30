import { describe, expect, it } from "vitest";
import { PerspectiveCamera } from "three";
import fixture from "./🔣️.json";
import { adaptiveOrbitCameraNear, setWorldCameraOwned, worldCameraOwned } from "../../../../../../../../../🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts";
import { parseWorldViewOptions, worldDefaultEdgesShown } from "../../🌤️view-environment/🟦️.ts";

describe("world view environment", () => {
  it("preserves authored options and explicit edge visibility", () => {
    expect(parseWorldViewOptions(null)).toBeNull();
    const view = parseWorldViewOptions({ shading: "overlay", lighting: "outdoor", exposure: 2 });
    expect(view).toMatchObject({ shading: "overlay", lighting: "outdoor", exposure: 2 });
    expect(worldDefaultEdgesShown(false, undefined, view)).toBe(false);
    expect(worldDefaultEdgesShown(true, undefined, view)).toBe(true);
  });
  it("keeps valid near planes in the independent Three camera projection", () => {
    for (const row of fixture.cases) {
      const near = adaptiveOrbitCameraNear(row.distance);
      expect(near).toBe(row.near);
      const camera = new PerspectiveCamera(50, 1, near, 524288);
      expect(camera.projectionMatrix.elements.every(Number.isFinite)).toBe(true);
      expect(worldCameraOwned(camera)).toBe(false);
      setWorldCameraOwned(camera, "file-camera", true);
      expect(worldCameraOwned(camera)).toBe(true);
      setWorldCameraOwned(camera, "file-camera", false);
      expect(worldCameraOwned(camera)).toBe(false);
    }
  });
});
