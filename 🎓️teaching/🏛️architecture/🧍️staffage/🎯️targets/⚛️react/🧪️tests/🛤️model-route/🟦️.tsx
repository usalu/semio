/** 🛤️ 3D route projection and non-interactive playground overlay.
 * @see ./🥒️.feature */
import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Matrix4, Vector3 } from "three";
import { StaffageClock } from "@teaching/staffage-react";
import { cameraOf, projectionMatrix, viewMatrix } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import { ModelPlayground } from "../../🔨️modules/🧪️playground/🧊️model/🟦️.tsx";
import { routeOverlayPath } from "../../🔨️modules/🧪️playground/🧊️model/🛤️route/🟦️.ts";
import { routeVertices } from "../../🔨️modules/🧪️playground/🚶️movement/🟦️.ts";
import { newMatrices, viewerProjection } from "../../🔨️modules/🧊️spatial/🌊️projection/🟦️.ts";
import { TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const placement = { ...TRACK_DEFAULTS, id: "one", asset: sampleFigure.id, xM: 0, zM: 0, yawDeg: 0, mirrored: false, pick: { kind: "pose" as const, pose: "stand" }, offsetS: 0, path: [{ xM: 1, zM: 1 }, { xM: 2, zM: 0 }] };
const resizeCallbacks: ResizeObserverCallback[] = [];
beforeEach(() => {
  resizeCallbacks.length = 0;
  vi.stubGlobal("ResizeObserver", class { constructor(callback: ResizeObserverCallback) { resizeCallbacks.push(callback); } observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(640);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(400);
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 640, bottom: 400, width: 640, height: 400, toJSON: () => ({}) });
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("projects the sampled world curve with the same camera as Three.js", () => {
  const camera = cameraOf("perspective");
  const projection = viewerProjection({ getCamera: () => camera } as never, { clientWidth: 640, clientHeight: 400 }, newMatrices())!;
  const result = routeOverlayPath(placement, projection);
  const pairs = [...result.matchAll(/[ML](-?[\d.]+),(-?[\d.]+)/gu)].map((match) => [Number(match[1]), Number(match[2])]);
  const transform = new Matrix4().fromArray(projectionMatrix(camera, 640 / 400)).multiply(new Matrix4().fromArray(viewMatrix(camera)));
  const vertices = routeVertices(placement);
  expect(pairs).toHaveLength(vertices.length);
  for (const index of [0, Math.floor(vertices.length / 2), vertices.length - 1]) {
    const point = vertices[index]!.point;
    const projected = new Vector3(point.zM, 0, point.xM).applyMatrix4(transform);
    expect(pairs[index]![0]).toBeCloseTo((projected.x / 2 + 0.5) * 640, 1);
    expect(pairs[index]![1]).toBeCloseTo((0.5 - projected.y / 2) * 400, 1);
  }
});

it("breaks the path when samples are hidden behind the camera", () => {
  const path = routeOverlayPath(placement, { project: (point, out) => { if (point.x > 0.6 && point.x < 1.4) return false; out[0] = point.x; out[1] = point.z; return true; } });
  expect(path.match(/M/gu)).toHaveLength(2);
});

it("shows a non-intercepting route only for the selected actor and updates with the camera", async () => {
  const clock = new StaffageClock({ fps: 30, durationS: 3, playing: false, reducedMotion: true });
  const base = { placements: [placement], assets: new Map([[sampleFigure.id, sampleFigure]]), scale: 100, view: "light-solid" as const, style: "realistic" as const, camera: "perspective" as const, surface: "white", language: "en" as const, clock, timelineS: 3, selected: "one", settleMs: 0 };
  const view = render(<ModelPlayground {...base} />);
  const overlay = view.container.querySelector<SVGSVGElement>("[data-model-route]")!;
  await waitFor(() => expect(overlay.querySelector("path")!.getAttribute("d")).toMatch(/^M/u), { timeout: 60000 });
  const first = overlay.querySelector("path")!.getAttribute("d");
  expect(overlay.getAttribute("aria-hidden")).toBe("true");
  expect(overlay.style.pointerEvents).toBe("none");
  view.rerender(<ModelPlayground {...base} camera="plan" />);
  await waitFor(() => expect(overlay.querySelector("path")!.getAttribute("d")).not.toBe(first));
  const plan = overlay.querySelector("path")!.getAttribute("d");
  vi.spyOn(HTMLCanvasElement.prototype, "clientWidth", "get").mockReturnValue(320);
  for (const callback of resizeCallbacks) callback([], {} as ResizeObserver);
  await waitFor(() => expect(overlay.querySelector("path")!.getAttribute("d")).not.toBe(plan));
  view.rerender(<ModelPlayground {...base} selected={null} />);
  await waitFor(() => expect(overlay.querySelector("path")!.getAttribute("d")).toBe(""));
  view.rerender(<ModelPlayground {...base} placements={[{ ...placement, path: [] }]} />);
  expect(overlay.querySelector("path")!.getAttribute("d")).toBe("");
  clock.dispose();
}, 60000);
