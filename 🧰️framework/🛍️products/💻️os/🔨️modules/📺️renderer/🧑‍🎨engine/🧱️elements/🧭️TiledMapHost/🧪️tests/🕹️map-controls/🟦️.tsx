/** 🧪️ `TiledMapHost` on-map controls, own position and cursor feedback over a stubbed map session and geolocation, the accuracy circle checked against d3-geo. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { geoDistance, geoMercator } from "d3-geo";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { locateMapViewer } from "../../📍️map-location/🟦️.ts";
import { mapExtentAround } from "../../🧭️map-navigation/🟦️.ts";
import editing from "../🧫️fixtures/🖊️editing/🔣️.json";
import fixture from "../🧫️fixtures/🌐️place-lookup/🔣️.json";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const { position } = fixture;
const size = { width: 800, height: 600 };
const projection = geoMercator().center([position.longitude, position.latitude]).scale(200_000).translate([size.width / 2, size.height / 2]);

function sceneNode(tool: string): UiComponentSceneNode {
  return {
    type: "componentScene",
    controllerId: "controller",
    surfaceId: "surface",
    componentKind: "tiled-map",
    tiledMap: {
      mapDescriptorJson: JSON.stringify({ overlays: editing.overlays, policy: editing.policy, editing: { tool, snap: true } }),
      cameraJson: '{"x":0,"y":0,"zoom":2}',
      renderMode: "vector",
      vectorStyle: "default",
      lodMode: "automatic",
      tileUrlTemplate: "/tiles/{z}/{x}/{y}.png",
      vectorTileUrlTemplate: "/tiles/{z}/{x}/{y}.pbf",
      layerVisibilityJson: "{}",
      layerStrokeScaleJson: "{}",
      selectionJson: "{}",
      hoverJson: "null",
      selectionMethod: "rectangle",
      selectionMode: "feature",
    },
  };
}

function stubSession() {
  return {
    attachCanvas: vi.fn(async () => {}),
    attachCanvas2d: vi.fn(),
    setSize: vi.fn(),
    reclampCamera: vi.fn(),
    renderFrame: vi.fn(),
    setCamera: vi.fn(),
    frameCamera: vi.fn(),
    cameraJson: () => '{"x":0,"y":0,"zoom":2}',
    cameraLimitsJson: () => '{"min":0.05,"max":64}',
    fitWorldCamera: vi.fn(),
    wheelScreen: vi.fn(),
    pointerDownScreen: vi.fn(),
    pointerMoveScreen: vi.fn(),
    pointerUpScreen: vi.fn(),
    syncMapJson: vi.fn(),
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
    hitTestFeatureJson: vi.fn(() => "null"),
    lonLatAtScreenJson: (x: number, y: number) => JSON.stringify(projection.invert!([x, y])),
    free: vi.fn(),
  };
}

const disposals: (() => void)[] = [];
afterEach(() => {
  cleanup();
  disposals.splice(0).forEach((dispose) => dispose());
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  Reflect.deleteProperty(navigator, "geolocation");
  vi.useRealTimers();
  createMapSession.mockReset();
});

async function mount(tool: string, locale: "en" | "de" = "en") {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(size.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(size.height);
  const session = stubSession();
  createMapSession.mockResolvedValue(session);
  const language = createShellI18nInstance(locale);
  disposals.push(() => disposeShellI18nInstance(language));
  const onAction = vi.fn();
  const view = render(<UiI18nProvider instance={language}><TiledMapHost node={sceneNode(tool)} onAction={onAction} /></UiI18nProvider>);
  const settle = async () => { await act(async () => { await vi.advanceTimersByTimeAsync(100); }); };
  await settle();
  const canvas = view.container.querySelector("canvas")!;
  const control = (name: string) => view.container.querySelector<HTMLButtonElement>(`[data-map-control="${name}"]`)!;
  const move = async (x: number, y: number) => { fireEvent.pointerMove(canvas, { pointerId: 1, pointerType: "mouse", clientX: x, clientY: y }); await settle(); };
  return { view, session, onAction, settle, canvas, control, move };
}

describe("map controls", () => {
  it.each([
    { locale: "en" as const, names: ["Zoom in", "Zoom out", "Whole world", "My position"] },
    { locale: "de" as const, names: ["Vergrößern", "Verkleinern", "Ganze Welt", "Meine Position"] },
  ])("zooms and shows the world from named buttons ($locale)", async ({ locale, names }) => {
    const { view, session, onAction, control } = await mount("select", locale);
    const column = view.container.querySelector('[data-map-column="end"]')!;
    expect(column.querySelector("[data-map-controls]")).not.toBeNull();
    for (const name of names) expect(view.getByRole("button", { name })).toBeTruthy();
    onAction.mockClear();
    fireEvent.click(control("zoomIn"));
    fireEvent.click(control("zoomOut"));
    expect(session.wheelScreen.mock.calls).toEqual([[400, 300, -220], [400, 300, 220]]);
    fireEvent.click(control("wholeWorld"));
    expect(session.fitWorldCamera).toHaveBeenCalled();
    expect(onAction.mock.calls.map(([call]) => call.action)).toEqual(["setCamera", "setCamera", "setCamera"]);
  });

  it("reads the position only on click, frames and marks it, and removes the mark", async () => {
    const getCurrentPosition = vi.fn((success: PositionCallback) => success({ coords: position } as unknown as GeolocationPosition));
    Object.defineProperty(navigator, "geolocation", { configurable: true, value: { getCurrentPosition } });
    const { view, session, onAction, control, settle } = await mount("select");
    expect(getCurrentPosition).not.toHaveBeenCalled();
    onAction.mockClear();
    await act(async () => { fireEvent.click(control("myPosition")); });
    await settle();
    const framing = JSON.parse(session.frameCamera.mock.lastCall![0] as string);
    expect(framing.x).toBeCloseTo(position.longitude / 180, 6);
    const radius = Number(view.container.querySelector("[data-map-accuracy]")!.getAttribute("r"));
    const north: [number, number] = [position.longitude, position.latitude + (position.accuracy / 6_378_137) * (180 / Math.PI)];
    expect(geoDistance([position.longitude, position.latitude], north) * 6_378_137).toBeCloseTo(position.accuracy, 6);
    expect(radius).toBeCloseTo(projection([position.longitude, position.latitude])![1] - projection(north)![1], 0);
    expect(view.container.querySelector("[data-map-mark-status]")!.textContent).toBe("Your position is shown, accurate to 250 m");
    expect(onAction.mock.calls.map(([call]) => call.action)).toEqual(["setCamera"]);
    fireEvent.click(control("removeMark"));
    expect(view.container.querySelector("[data-map-place-mark]")).toBeNull();
  });

  it.each([
    { code: 1, state: "denied", en: "Location access was denied. Allow it in the browser settings." },
    { code: 2, state: "unavailable", en: "Your position is not available." },
    { code: 3, state: "timeout", en: "Finding your position took too long." },
  ])("says why the position is missing ($state)", async ({ code, state, en }) => {
    const getCurrentPosition = (_success: PositionCallback, failure: PositionErrorCallback) => failure({ code } as GeolocationPositionError);
    Object.defineProperty(navigator, "geolocation", { configurable: true, value: { getCurrentPosition } });
    const { view, control } = await mount("select");
    await act(async () => { fireEvent.click(control("myPosition")); });
    const message = view.container.querySelector(`[data-map-location="${state}"]`)!;
    expect(message.querySelector('[role="status"]')!.textContent).toBe(en);
    fireEvent.click(control("dismiss"));
    expect(view.container.querySelector("[data-map-location]")).toBeNull();
  });

  it("answers unavailable without a geolocation and reaches the accuracy in every direction", async () => {
    expect(await locateMapViewer(undefined)).toEqual({ failure: "unavailable" });
    const [west, south, east, north] = mapExtentAround([position.longitude, position.latitude], 1000);
    for (const edge of [[west, position.latitude], [east, position.latitude], [position.longitude, south], [position.longitude, north]] as [number, number][]) {
      expect(geoDistance([position.longitude, position.latitude], edge) * 6_378_137).toBeCloseTo(1000, -1);
    }
  });
});

describe("map layout", () => {
  it("keeps the lower left empty and stacks search, controls, actions, readout and credits in the right column", async () => {
    const { view, move } = await mount("select");
    await move(300, 200);
    const start = view.container.querySelector('[data-map-column="start"]')!;
    const end = view.container.querySelector('[data-map-column="end"]')!;
    expect(start.querySelector("[data-map-readout], [data-map-actions]")).toBeNull();
    const rows = ["[data-map-place-finder]", "[data-map-controls]", "[data-map-dock]", "[data-map-credits]"].map((selector) => end.querySelector(`:scope > ${selector}`)!);
    expect([...end.children].filter((child) => rows.includes(child))).toEqual(rows);
    expect(rows[2]!.querySelector("[data-map-readout] [data-map-scale-bar]")).not.toBeNull();
    expect(rows[2]!.querySelector("[data-map-readout] [data-map-pointer-readout]")).not.toBeNull();
    expect(rows[0]!.classList.contains("z-10")).toBe(true);
  });
});

describe("map cursor", () => {
  it("points at features and clusters, grabs while panning and crosses while drawing", async () => {
    const { session, canvas, move, settle } = await mount("select");
    await move(10, 10);
    expect(canvas.style.cursor).toBe("");
    for (const hit of ['{"kind":"position","id":"a"}', '{"kind":"cluster","camera":[0,0,3]}']) {
      session.hitTestFeatureJson.mockReturnValue(hit);
      await move(20, 20);
      expect(canvas.style.cursor).toBe("pointer");
    }
    fireEvent.pointerDown(canvas, { pointerId: 2, pointerType: "mouse", button: 1, clientX: 20, clientY: 20 });
    expect(canvas.style.cursor).toBe("grabbing");
    fireEvent.pointerUp(window, { pointerId: 2, pointerType: "mouse", button: 1, clientX: 40, clientY: 20 });
    await settle();
    expect(canvas.style.cursor).toBe("");
    expect(canvas.classList.contains("cursor-crosshair")).toBe(false);
    cleanup();
    const drawing = await mount("drawLine");
    expect(drawing.canvas.classList.contains("cursor-crosshair")).toBe(true);
    drawing.session.hitTestFeatureJson.mockReturnValue('{"kind":"position","id":"a"}');
    await drawing.move(20, 20);
    expect(drawing.canvas.style.cursor).toBe("");
  });
});
