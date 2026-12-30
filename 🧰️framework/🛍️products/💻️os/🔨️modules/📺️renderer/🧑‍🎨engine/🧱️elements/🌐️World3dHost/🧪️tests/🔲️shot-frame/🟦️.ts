/** 🔲️ Laws of the shot frame on the neutral shot-frame fixture, with three.js projection as the oracle: what the frame of a view holds is what the shot draws. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act, cleanup, render } from "@testing-library/react";
import { createElement, useRef } from "react";
import { OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useWorldShotViewportReportV1, worldShotFitLensV1, worldShotFrameV1, worldShotZoomAtViewportV1, worldShotZoomFactorV1, type WorldShotExtentV1 } from "../../🔲️shot-frame/🟦️.ts";
import { fitCameraFromBounds, type WorldParsedCameraState } from "../../🔭️scene-schema/🟦️.ts";

type Pair = [number, number];
type Triple = [number, number, number];
const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../🧫️fixtures/🔲️shot-frame/🔣️.json"), "utf8")) as {
  center: Triple; radius: number; padding: number; fov: number; eye: Triple;
  cases: { name: string; viewport: Pair; sheet: Pair; frame: Pair; parallelFactor: number; perspectiveFactor: number }[];
  invalid: { viewport: Pair; sheet: Pair }[];
  reopened: { name: string; seen: Pair; now: Pair; sheet: Pair; parallelZoom: number; perspectiveZoom: number }[];
};
const extent = ([width, height]: Pair): WorldShotExtentV1 => ({ width, height });
const points = [-1, 1].flatMap((x) => [-1, 1].flatMap((y) => [-1, 1].map((z) => fixture.center.map((part, axis) => part + [x, y, z][axis]! * fixture.radius * 0.5) as Triple)));

function projected(pose: { position: Triple; target: Triple; zoom: number }, projection: string, size: WorldShotExtentV1) {
  const camera = projection === "orthographic" ? new OrthographicCamera(size.width / -2, size.width / 2, size.height / 2, size.height / -2, 0.1, 10_000) : new PerspectiveCamera(fixture.fov, size.width / size.height, 0.1, 10_000);
  camera.up.set(0, 0, 1);
  camera.position.fromArray(pose.position);
  camera.lookAt(...pose.target);
  camera.zoom = pose.zoom;
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld(true);
  return points.map((point) => new Vector3(...point).project(camera));
}

describe.each(fixture.cases)("shot frame: $name", ({ viewport, sheet, frame, parallelFactor, perspectiveFactor }) => {
  const held = (seen: Vector3[], drawn: Vector3[]) => drawn.forEach((point, index) => {
    expect((seen[index]!.x * viewport[0]) / frame[0]).toBeCloseTo(point.x, 9);
    expect((seen[index]!.y * viewport[1]) / frame[1]).toBeCloseTo(point.y, 9);
  });

  it("is the largest box of the sheet's aspect in the view", () => {
    const box = worldShotFrameV1(extent(viewport), extent(sheet));
    expect([box.width, box.height]).toEqual([expect.closeTo(frame[0], 9), expect.closeTo(frame[1], 9)]);
  });

  for (const [projection, factor] of [["orthographic", parallelFactor], ["perspective", perspectiveFactor]] as const) {
    it(`a ${projection} shot zoomed by the factor draws what the frame holds`, () => {
      expect(worldShotZoomFactorV1(projection, extent(viewport), extent(sheet))).toBeCloseTo(factor, 12);
      const pose = { position: fixture.eye, target: fixture.center, zoom: 1.7 };
      held(projected(pose, projection, extent(viewport)), projected({ ...pose, zoom: pose.zoom * factor }, projection, extent(sheet)));
    });

    it(`a ${projection} fit inside the frame shows what a fitted shot draws`, () => {
      const camera = { position: fixture.eye, target: fixture.center, zoom: 1, fov: fixture.fov, projection, projectionFrame: "preserveCamera", explicitProjection: true } as WorldParsedCameraState;
      const lens = worldShotFitLensV1(projection, extent(viewport), extent(sheet))!;
      const view = fitCameraFromBounds(fixture.center, fixture.radius, camera, fixture.padding, lens.aspect, lens.size);
      expect(lens.aspect).toBeCloseTo(frame[0] / frame[1], 9);
      const shot = fitCameraFromBounds(fixture.center, fixture.radius, camera, fixture.padding, sheet[0] / sheet[1], extent(sheet));
      held(projected({ ...view, zoom: lens.zoom ?? view.zoom }, projection, extent(viewport)), projected(shot, projection, extent(sheet)));
    });
  }
});

describe("shot frame: sizes without a positive area", () => {
  it.each(fixture.invalid)("has no frame for $viewport over $sheet", ({ viewport, sheet }) => {
    expect(worldShotFrameV1(extent(viewport), extent(sheet))).toBeNull();
    expect(worldShotZoomFactorV1("perspective", extent(viewport), extent(sheet))).toBeNull();
    expect(worldShotFitLensV1("perspective", extent(viewport), extent(sheet))).toBeNull();
    expect(worldShotZoomAtViewportV1("orthographic", 1, extent(viewport), extent(viewport), extent(sheet))).toBeNull();
  });
});

describe.each(fixture.reopened)("shot frame: $name", ({ seen, now, sheet, parallelZoom, perspectiveZoom }) => {
  for (const [projection, zoom] of [["orthographic", parallelZoom], ["perspective", perspectiveZoom]] as const) {
    it(`keeps what the frame of a ${projection} view holds`, () => {
      const converted = worldShotZoomAtViewportV1(projection, 2, extent(seen), extent(now), extent(sheet))!;
      expect(converted).toBeCloseTo(zoom, 9);
      const held = (viewport: Pair, at: number) => {
        const frame = worldShotFrameV1(extent(viewport), extent(sheet))!;
        return projected({ position: fixture.eye, target: fixture.center, zoom: at }, projection, extent(viewport)).map((point) => [(point.x * viewport[0]) / frame.width, (point.y * viewport[1]) / frame.height]);
      };
      held(now, converted).flat().forEach((value, index) => expect(value).toBeCloseTo(held(seen, 2).flat()[index]!, 9));
    });
  }
});

describe("shot viewport report", () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("reports a positive changed viewport once and disconnects", () => {
    let notify: (() => void) | undefined;
    const disconnect = vi.fn();
    class Observer {
      constructor(callback: () => void) {
        notify = callback;
      }
      observe() {}
      disconnect = disconnect;
    }
    vi.stubGlobal("ResizeObserver", Observer);
    const report = vi.fn();
    function Subject({ enabled }: { enabled: boolean }) {
      const ref = useRef<HTMLDivElement>(null);
      useWorldShotViewportReportV1(ref, enabled, report);
      return createElement("div", { ref, "data-testid": "host" });
    }
    const view = render(createElement(Subject, { enabled: true }));
    const host = view.getByTestId("host");
    Object.defineProperties(host, { clientWidth: { configurable: true, value: 100 }, clientHeight: { configurable: true, value: 80 } });
    act(() => notify?.());
    act(() => notify?.());
    expect(report).toHaveBeenCalledTimes(1);
    Object.defineProperty(host, "clientWidth", { configurable: true, value: 110 });
    act(() => notify?.());
    expect(report).toHaveBeenCalledTimes(2);
    view.rerender(createElement(Subject, { enabled: false }));
    expect(disconnect).toHaveBeenCalled();
    act(() => notify?.());
    expect(report).toHaveBeenCalledTimes(2);
  });
});
