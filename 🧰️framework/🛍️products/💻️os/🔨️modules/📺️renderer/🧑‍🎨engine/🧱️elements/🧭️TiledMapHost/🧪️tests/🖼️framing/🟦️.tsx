import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { afterEach, expect, it, vi } from "vitest";
import { KeptViewDocumentContext, keptViewStorageKeyV1 } from "../../../💾️kept-view/🟦️.ts";
import { TiledMapHost } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🖼️framing/🔣️.json";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const node: UiComponentSceneNode = {
  type: "componentScene",
  controllerId: "controller",
  surfaceId: "surface",
  componentKind: "tiled-map",
  tiledMap: {
    mapDescriptorJson: "{}",
    cameraJson: JSON.stringify(fixture.framing),
    renderMode: "vector",
    vectorStyle: "default",
    lodMode: "automatic",
    tileUrlTemplate: "/tiles/{z}/{x}/{y}.png",
    vectorTileUrlTemplate: "/tiles/{z}/{x}/{y}.pbf",
    layerVisibilityJson: "{}",
    layerStrokeScaleJson: "{}",
    selectionJson: "[]",
    hoverJson: "{}",
    selectionMethod: "rectangle",
    selectionMode: "feature",
  },
};

function stubSession() {
  const camera = { x: 0, y: 0, zoom: 1 };
  return {
    camera,
    attachCanvas: vi.fn(async () => {}),
    attachCanvas2d: vi.fn((_canvas: HTMLCanvasElement, _width: number, _height: number, _dpr: number): void => { throw new Error("Canvas2D unavailable"); }),
    setSize: vi.fn(),
    renderFrame: vi.fn(),
    setCamera: vi.fn((x: number, y: number, zoom: number) => Object.assign(camera, { x, y, zoom })),
    cameraJson: () => JSON.stringify(camera),
    cameraLimitsJson: () => '{"min":0.05,"max":64}',
    fitWorldCamera: vi.fn(),
    frameCamera: vi.fn((..._: unknown[]) => { Object.assign(camera, fixture.resolved); return true; }),
    reclampCamera: vi.fn(),
    pointerDownScreen: vi.fn(),
    syncMapJson: vi.fn(),
    lonLatAtScreenJson: () => "null",
    visibleVectorTilesJson: () => "[]",
    visibleVectorTilesRevision: () => 1,
    prefetchVectorTilesJson: () => "[]",
    setRenderMode: vi.fn(),
    setVectorStyle: vi.fn(),
    setLodMode: vi.fn(),
    setLayerVisibilityJson: vi.fn(),
    setLayerStrokeScaleJson: vi.fn(),
    syncInteraction: vi.fn(),
    setMapThemeJson: vi.fn(),
    rendererReady: () => true,
    free: vi.fn(),
  };
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
  createMapSession.mockReset();
});

it("resolves a framing camera against the window and hands the plain camera back to the guest", async () => {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(fixture.viewport.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(fixture.viewport.height);
  const session = stubSession();
  createMapSession.mockResolvedValueOnce(session);
  const onAction = vi.fn();
  const language = createShellI18nInstance("en");
  try {
    const view = render(<UiI18nProvider instance={language}><TiledMapHost node={node} onAction={onAction} /></UiI18nProvider>);
    for (let attempt = 0; attempt < 3; attempt++) {
      await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    }
    expect(session.frameCamera.mock.calls.map(([cameraJson]) => JSON.parse(cameraJson))).toContainEqual(fixture.framing);
    expect(session.fitWorldCamera).not.toHaveBeenCalled();
    expect(onAction).toHaveBeenCalledWith({ controllerId: "controller", action: "setCamera", args: { surfaceId: "surface", camera: fixture.resolved } });
    view.unmount();
  } finally {
    disposeShellI18nInstance(language);
  }
});

it("keeps the guest's camera when only the window changes its size", async () => {
  vi.useFakeTimers();
  const height = vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(fixture.viewport.height);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(fixture.viewport.width);
  const resized: ((entries: []) => void)[] = [];
  vi.stubGlobal("ResizeObserver", class { constructor(notify: (entries: []) => void) { resized.push(notify); } observe() {} unobserve() {} disconnect() {} });
  const session = stubSession();
  createMapSession.mockResolvedValueOnce(session);
  const onAction = vi.fn();
  const language = createShellI18nInstance("en");
  const wait = async () => { for (let attempt = 0; attempt < 3; attempt++) await act(async () => { await vi.advanceTimersByTimeAsync(100); }); };
  try {
    const plain = { ...node, tiledMap: { ...node.tiledMap!, cameraJson: JSON.stringify(fixture.resolved) } };
    const view = render(<UiI18nProvider instance={language}><TiledMapHost node={plain} onAction={onAction} /></UiI18nProvider>);
    await wait();
    onAction.mockClear();
    const sizes = session.setSize.mock.calls.length;
    height.mockReturnValue(fixture.resizedHeight);
    for (const notify of resized) notify([]);
    await wait();
    expect(session.setSize.mock.calls.length).toBeGreaterThan(sizes);
    expect(onAction).not.toHaveBeenCalledWith(expect.objectContaining({ action: "setCamera" }));
    view.unmount();
  } finally {
    vi.unstubAllGlobals();
    disposeShellI18nInstance(language);
  }
});

it("puts a kept view back at its own zoom although the map is still starting", async () => {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(fixture.viewport.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(fixture.viewport.height);
  localStorage.setItem(keptViewStorageKeyV1("kept"), JSON.stringify({ surface: fixture.keptView }));
  const session = { ...stubSession(), cameraLimitsJson: () => JSON.stringify(fixture.limits) };
  createMapSession.mockResolvedValueOnce(session);
  const onAction = vi.fn();
  const language = createShellI18nInstance("en");
  try {
    const plain = { ...node, tiledMap: { ...node.tiledMap!, cameraJson: JSON.stringify(fixture.resolved) } };
    const view = render(<UiI18nProvider instance={language}><KeptViewDocumentContext.Provider value="kept"><TiledMapHost node={plain} onAction={onAction} /></KeptViewDocumentContext.Provider></UiI18nProvider>);
    for (let attempt = 0; attempt < 3; attempt++) await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(session.camera).toEqual(fixture.keptView);
    expect(onAction.mock.calls.filter(([call]) => call.action === "setCamera").map(([call]) => call.args.camera)).toEqual([fixture.keptView]);
    view.unmount();
  } finally {
    localStorage.clear();
    disposeShellI18nInstance(language);
  }
});
