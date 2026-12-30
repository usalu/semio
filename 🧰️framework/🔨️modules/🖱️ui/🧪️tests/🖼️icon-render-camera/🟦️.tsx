import type { IconRenderRequest } from "@semio-tech/ui-styling";
import * as ui from "@semio-tech/ui-react/source";
import Ajv from "ajv";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🖼️icon-render-camera/🔣️.json";
import frustum from "../🧫️fixtures/🖼️icon-render-camera/🔭️frustum.json";
/** 📐️ three.js itself, the oracle the icon camera is measured against (a test of the ui module, the library's interface owner). */
import * as THREE from "three";

/** 🖼️ The icon renderer's camera: an orthographic shot keeps its zoom, a fitted shot recomputes it from the
 * model bounds. */
export async function registerIconRenderCameraTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("@semio-tech/ui-react/source"), "buildIconCamera" | "iconRenderCameraPose">): Promise<void> {
  const { buildIconCamera, iconRenderCameraPose } = dependencies;
  const { describe, expect, it } = vitest;
  describe("icon camera projection contract", () => {
    it("validates the shared language-neutral camera cases", () => {
    });
    for (const sample of fixture.cases) {
      it(sample.id, () => {
        const { minimum, maximum } = sample.model;
        const vertices = (sample.model as { vertices?: number[][] }).vertices;
        const geometry = vertices ? new THREE.BufferGeometry().setFromPoints(vertices.map((point) => new THREE.Vector3(...(point as [number, number, number])))) : new THREE.BoxGeometry(...minimum.map((value, axis) => maximum[axis] - value) as [number, number, number]);
        const model = new THREE.Mesh(geometry);
        const transform = (sample.request as { transform?: { rotation: number[] } }).transform;
        if (vertices) model.quaternion.fromArray(transform!.rotation);
        else model.position.set(...minimum.map((value, axis) => (maximum[axis] + value) / 2) as [number, number, number]);
        model.updateMatrixWorld(true);
        const request: IconRenderRequest = {
          ...sample.request,
          format: sample.request.format as IconRenderRequest["format"],
          camera: { ...sample.request.camera, position: [sample.request.camera.position[0], sample.request.camera.position[1], sample.request.camera.position[2]], target: [sample.request.camera.target[0], sample.request.camera.target[1], sample.request.camera.target[2]], projection: sample.request.camera.projection === "orthographic" ? "orthographic" : "perspective" },
          lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" },
        };
        const pose = iconRenderCameraPose(request, model);
        const camera = buildIconCamera(request, pose) as THREE.PerspectiveCamera | THREE.OrthographicCamera;
        camera.updateMatrixWorld(true);
        for (const field of ["position", "target"] as const) {
          pose[field].forEach((value, axis) => expect(Math.abs(value - sample.expected[field][axis])).toBeLessThan(fixture.tolerance));
        }
        expect(Math.abs(pose.zoom - sample.expected.zoom)).toBeLessThan(fixture.tolerance);
        expect(camera instanceof THREE.OrthographicCamera).toBe(sample.request.camera.projection === "orthographic");
        if (camera instanceof THREE.PerspectiveCamera) expect(Math.abs(camera.getEffectiveFOV() - sample.expected.effectiveFov)).toBeLessThan(fixture.tolerance);
        const projected = new THREE.Vector3(...pose.target).project(camera);
        expect(Math.abs(projected.x - sample.expected.targetNdc[0])).toBeLessThan(fixture.tolerance);
        expect(Math.abs(projected.y - sample.expected.targetNdc[1])).toBeLessThan(fixture.tolerance);
        if (camera instanceof THREE.OrthographicCamera) {
          const right = new THREE.Vector3().setFromMatrixColumn(camera.matrixWorld, 0);
          const next = new THREE.Vector3(...pose.target).add(right).project(camera);
          expect(Math.abs((next.x - projected.x) * sample.preview.width / 2 - sample.expected.previewZoom)).toBeLessThan(fixture.tolerance);
        }
        geometry.dispose();
      });
    }
  });
  describe("fitted camera clipping", () => {
    it("keeps the existing far plane for a manual camera", () => {
      const request: IconRenderRequest = { assetUrl: "mesh://box", width: 256, height: 256, format: "svg", fit: { enabled: false }, camera: { position: [0, -30000, 0], target: [0, 0, 0], zoom: 1, projection: "orthographic" } };
      expect((buildIconCamera(request) as THREE.OrthographicCamera).far).toBe(10_000);
    });
    for (const sample of frustum.cases) it(sample.id, () => {
      const minimum = new THREE.Vector3().fromArray(sample.minimum), maximum = new THREE.Vector3().fromArray(sample.maximum);
      const size = maximum.clone().sub(minimum), center = maximum.clone().add(minimum).multiplyScalar(0.5);
      const mesh = new THREE.Mesh(new THREE.BoxGeometry(size.x, size.y, size.z));
      mesh.position.copy(center); mesh.updateMatrixWorld(true);
      const request: IconRenderRequest = { assetUrl: "mesh://box", width: 256, height: 256, format: "svg", fit: { enabled: true, padding: 1.25 }, camera: { position: sample.position as [number, number, number], target: sample.target as [number, number, number], zoom: 1, fov: 50, projection: sample.projection as "perspective" | "orthographic" } };
      const camera = buildIconCamera(request, iconRenderCameraPose(request, mesh)) as THREE.PerspectiveCamera | THREE.OrthographicCamera;
      camera.updateMatrixWorld(true);
      const visible = new THREE.Frustum().setFromProjectionMatrix(new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
      for (const x of [minimum.x, maximum.x]) for (const y of [minimum.y, maximum.y]) for (const z of [minimum.z, maximum.z]) expect(visible.containsPoint(new THREE.Vector3(x, y, z))).toBe(true);
      expect(camera.far).toBeGreaterThanOrEqual(10_000);
      mesh.geometry.dispose();
    });
  });
  describe("iconRenderCameraPose", () => {
    it("builds an orthographic camera for orthographic shots", () => {
      const request: IconRenderRequest = {
        assetUrl: "mesh://x",
        width: 256,
        height: 256,
        format: "svg" as const,
        lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" },
        camera: { position: [10, -10, 8], target: [0, 0, 0], zoom: 42, projection: "orthographic" as const },
      };
      const camera = buildIconCamera(request);
      expect((camera as THREE.OrthographicCamera).isOrthographicCamera).toBe(true);
      expect((camera as THREE.OrthographicCamera).zoom).toBe(42);
    });
    it("recomputes orthographic zoom when fit is enabled", () => {
      const mesh = new THREE.Mesh(new THREE.BoxGeometry(4, 4, 4));
      const request: IconRenderRequest = {
        assetUrl: "mesh://x",
        width: 256,
        height: 256,
        format: "svg" as const,
        fit: { enabled: true, padding: 1.25 },
        lights: { ambientIntensity: 1, ambientColor: "#fff", sunAzimuth: 0, sunElevation: 45, sunIntensity: 1, sunColor: "#fff" },
        camera: { position: [10, -10, 8], target: [0, 0, 0], zoom: 200, projection: "orthographic" as const },
      };
      const pose = iconRenderCameraPose(request, mesh);
      expect(pose.projection).toBe("orthographic");
      expect(pose.zoom).toBeLessThan(50);
      expect(pose.zoom).toBeGreaterThan(1);
    });
  });
}

await registerIconRenderCameraTests(await import("vitest"), ui);

describe("icon shot guide chrome", () => {
  it.each(["rectangle", "ellipse"] as const)("docks the dimensions inside a %s crop", (shape) => {
    const view = render(
      <ui.LevelProvider level="pane">
        <ui.IconShotFrame width={256} height={128} shape={shape} />
      </ui.LevelProvider>,
    );
    const frame = view.container.querySelector("[data-icon-shot-frame]")!;
    const chip = frame.querySelector("[data-glass-chip]")!;
    expect(frame.getAttribute("data-icon-shot-shape")).toBe(shape);
    expect(frame.classList.contains("overflow-hidden")).toBe(true);
    expect(chip.getAttribute("data-level")).toBe("panel");
    expect(chip.classList.contains("bottom-0")).toBe(true);
    expect(chip.classList.contains("ui-glass")).toBe(true);
    expect(chip.textContent).toBe("256×128");
    view.rerender(<ui.IconShotFrame width={256} height={128} shape={shape} badge={false} />);
    expect(view.container.querySelector("[data-glass-chip]")).toBeNull();
    view.unmount();
  });
});
