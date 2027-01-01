import type { IconRenderRequest } from "@semio-tech/ui-styling";
import * as ui from "@semio-tech/ui-react/source";
import Ajv from "ajv";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🖼️icon-render-camera/🔣️.json";
import frustum from "../🧫️fixtures/🖼️icon-render-camera/🔭️frustum.json";
/** 📐️ three.js itself, the oracle the icon camera is measured against (a test of the ui module, the library's interface owner). */
import * as THREE from "three";
import { iconRenderOrthoZoomForRadius } from "../../🎯️targets/⚛️react/🔌️host-ports/🟦️";

/** 🖼️ The icon renderer's camera: an orthographic shot keeps its zoom, a fitted shot recomputes it from the
 * model bounds. */
export async function registerIconRenderCameraTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("@semio-tech/ui-react/source"), "buildIconCamera" | "iconRenderCameraPose">): Promise<void> {
  const { buildIconCamera, iconRenderCameraPose } = dependencies;
  const { describe, expect, it } = vitest;
  describe("icon camera projection contract", () => {
    it("validates the shared language-neutral camera cases", () => {
      const positive = { type: "number", exclusiveMinimum: 0 };
      const vector = (length: number) => ({ type: "array", items: { type: "number" }, minItems: length, maxItems: length });
      const size = { width: positive, height: positive };
      const object = (properties: Record<string, object>) => ({ type: "object", properties, required: Object.keys(properties) });
      const pose = { position: vector(3), target: vector(3), zoom: positive };
      const schema = object({
        schema: { const: "icon-render-camera-v1" },
        tolerance: positive,
        cases: { type: "array", minItems: 1, items: object({
          id: { type: "string", minLength: 1 },
          request: object({ ...size, camera: object({ ...pose, projection: { enum: ["orthographic", "perspective"] } }) }),
          model: object({ minimum: vector(3), maximum: vector(3) }),
          preview: object(size),
          expected: object({ ...pose, effectiveFov: positive, targetNdc: vector(2) }),
        }) },
      });
      const validate = new Ajv().compile(schema);
      expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
      expect(new Set(fixture.cases.map(({ id }) => id)).size).toBe(fixture.cases.length);
    });
    for (const sample of fixture.cases) {
      it(sample.id, () => {
        const { minimum, maximum } = sample.model;
        const vertices = (sample.model as { vertices?: number[][] }).vertices;
        const geometry = vertices ? new THREE.BufferGeometry().setFromPoints(vertices.map((point) => new THREE.Vector3(...(point as [number, number, number])))) : new THREE.BoxGeometry(...minimum.map((value, axis) => maximum[axis] - value) as [number, number, number]);
        const model = new THREE.Mesh(geometry);
        const transform = sample.request.transform;
        if (vertices) model.quaternion.fromArray(transform!.rotation);
        else model.position.set(...minimum.map((value, axis) => (maximum[axis] + value) / 2) as [number, number, number]);
        model.updateMatrixWorld(true);
        const request: IconRenderRequest = {
          ...sample.request,
          transform: transform && {
            position: [transform.position[0], transform.position[1], transform.position[2]],
            rotation: [transform.rotation[0], transform.rotation[1], transform.rotation[2], transform.rotation[3]],
            scale: [transform.scale[0], transform.scale[1], transform.scale[2]],
          } as const,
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
          const sphereNdcRadius = (sample.expected as { sphereNdcRadius?: number }).sphereNdcRadius;
          if (sphereNdcRadius !== undefined) {
            const sphere = new THREE.Box3().setFromObject(model).getBoundingSphere(new THREE.Sphere());
            const up = new THREE.Vector3().setFromMatrixColumn(camera.matrixWorld, 1);
            const edge = sphere.center.clone().addScaledVector(up, sphere.radius).project(camera);
            expect(Math.abs(edge.y - projected.y)).toBeCloseTo(sphereNdcRadius, 5);
          }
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
  describe("orthographic fit guards", () => {
    it("returns finite positive zoom for degenerate inputs", () => {
      for (const radius of [0, -1, NaN, Infinity, Number.MIN_VALUE]) {
        expect(Number.isFinite(iconRenderOrthoZoomForRadius(radius, 256, 128))).toBe(true);
        expect(iconRenderOrthoZoomForRadius(radius, 256, 128)).toBeGreaterThan(0);
      }
      for (const dimension of [0, -1, NaN, Infinity]) {
        expect(iconRenderOrthoZoomForRadius(1, dimension, 128)).toBe(1);
        expect(iconRenderOrthoZoomForRadius(1, 256, dimension)).toBe(1);
      }
      expect(iconRenderOrthoZoomForRadius(1, 256, 128, NaN)).toBeCloseTo(51.2);
    });
    it("keeps manual zoom for a degenerate model and applies explicit print scale", () => {
      const model = new THREE.Mesh(new THREE.BoxGeometry(0, 0, 0));
      const request: IconRenderRequest = { assetUrl: "mesh://point", width: 256, height: 128, format: "svg", fit: { enabled: true }, camera: { position: [0, -10, 0], target: [0, 0, 0], zoom: 42, projection: "orthographic" } };
      expect(iconRenderCameraPose(request, model).zoom).toBe(42);
      const smallModel = new THREE.Mesh(new THREE.BoxGeometry(1 / 256, 1 / 256, 1 / 256));
      expect(iconRenderCameraPose({ ...request, scale: 100, resolution: 96 }, smallModel).zoom).toBeCloseTo(1000 / 100 / 25.4 * 96);
      model.geometry.dispose();
      smallModel.geometry.dispose();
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
