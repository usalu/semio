/** 🤝️ `TiledMapHost` against the language-neutral map editing and measure fixtures the Rust map editor replays. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { formatArea, formatCoordinate, formatLength, pathLengthMetres, ringAreaSquareMetres, scaleBar } from "../../📏️map-geodesy/🟦️.ts";
import type { MapLonLat } from "../../📐️map-parsing/🟦️.ts";
import editing from "../../../../../../../../../🔨️modules/🗺️surface/🧪️tests/🧫️fixtures/✏️map-editing/🔣️.json";
import measures from "../../../../../../../../../🔨️modules/🗺️surface/🧪️tests/🧫️fixtures/📏️map-measures/🔣️.json";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const SCALE = editing.pixelsPerDegree;
const [width, height] = editing.centre.map((value) => value * 2);
const unproject = ({ x, y }: { x: number; y: number }): MapLonLat => [x / SCALE, -y / SCALE];
vi.mock("../../🔭️map-view/🟦️.ts", async (original) => ({
  ...(await original<typeof import("../../🔭️map-view/🟦️.ts")>()),
  mercatorView: (read: unknown, w: number, h: number) => ({ width: w, height: h, unproject: read, project: ([lon, lat]: MapLonLat) => ({ x: lon * 100, y: -lat * 100 }) }),
}));

const policy = { overlays: [...measures.legend].reverse().map(({ layer, geometry }) => ({ id: layer, geometry, granularity: layer })) };

const disposals: (() => void)[] = [];
afterEach(() => {
  cleanup();
  disposals.splice(0).forEach((dispose) => dispose());
  vi.restoreAllMocks();
  vi.useRealTimers();
  createMapSession.mockReset();
});

function stubSession() {
  const idle = () => vi.fn();
  return {
    attachCanvas: vi.fn(async () => {}), attachCanvas2d: idle(), setSize: idle(), reclampCamera: idle(), renderFrame: idle(), setCamera: idle(), frameCamera: idle(),
    cameraJson: () => '{"x":0,"y":0,"zoom":2}', cameraLimitsJson: () => '{"min":0.05,"max":64}', fitWorldCamera: idle(),
    pointerDownScreen: idle(), pointerMoveScreen: idle(), pointerUpScreen: idle(), syncMapJson: idle(),
    visibleVectorTilesJson: () => "[]", visibleVectorTilesRevision: () => 1, prefetchVectorTilesJson: () => "[]",
    setRenderMode: idle(), setVectorStyle: idle(), setLodMode: idle(), setLayerVisibilityJson: idle(), setLayerStrokeScaleJson: idle(),
    syncInteraction: idle(), setMapThemeJson: idle(), rendererReady: () => true, hitTestFeatureJson: vi.fn(() => "null"),
    lonLatAtScreenJson: (x: number, y: number) => JSON.stringify(unproject({ x, y })), free: idle(),
  };
}

async function mount(tool: string, snap: boolean, overlays: object, selected: readonly string[], locale: "en" | "de" = "en") {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(height);
  createMapSession.mockResolvedValue(stubSession());
  const language = createShellI18nInstance(locale);
  disposals.push(() => disposeShellI18nInstance(language));
  const onAction = vi.fn();
  const node: UiComponentSceneNode = {
    type: "componentScene",
    controllerId: "controller",
    surfaceId: "surface",
    componentKind: "tiled-map",
    tiledMap: {
      mapDescriptorJson: JSON.stringify({ overlays, policy, editing: { tool, snap } }),
      cameraJson: '{"x":0,"y":0,"zoom":2}',
      renderMode: "vector",
      vectorStyle: "default",
      lodMode: "automatic",
      tileUrlTemplate: "/tiles/{z}/{x}/{y}.png",
      vectorTileUrlTemplate: "/tiles/{z}/{x}/{y}.pbf",
      layerVisibilityJson: "{}",
      layerStrokeScaleJson: "{}",
      selectionJson: JSON.stringify({ routes: selected, regions: selected }),
      hoverJson: "null",
      selectionMethod: "rectangle",
      selectionMode: "feature",
    },
  };
  const view = render(<UiI18nProvider instance={language}><TiledMapHost node={node} onAction={onAction} /></UiI18nProvider>);
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  return { view, onAction, canvas: view.container.querySelector("canvas")! };
}

type FixtureEvent = { type: string; x?: number; y?: number; t?: number; alt?: boolean; key?: string; shift?: boolean };

function replay(view: Awaited<ReturnType<typeof mount>>["view"], canvas: HTMLCanvasElement, events: readonly FixtureEvent[]): void {
  const handles = () => [...view.container.querySelectorAll<HTMLButtonElement>("[data-map-handle]")];
  const under = (x: number, y: number) => ["vertex", "midpoint"].map((kind) => handles()
    .filter((handle) => handle.dataset.mapHandle === kind)
    .map((handle) => ({ handle, distance: Math.hypot(Number.parseFloat(handle.style.left) - x, Number.parseFloat(handle.style.top) - y) }))
    .filter(({ distance }) => distance <= 12)
    .sort((a, b) => a.distance - b.distance)[0]?.handle).find(Boolean);
  let pressed = false;
  for (const event of events) {
    const at = { pointerId: 1, pointerType: "mouse", button: 0, clientX: event.x, clientY: event.y, altKey: event.alt === true };
    const down = () => {
      pressed = true;
      fireEvent.pointerDown(under(event.x!, event.y!) ?? canvas, at);
    };
    const up = () => {
      pressed = false;
      const released = new PointerEvent("pointerup", { ...at, bubbles: true, cancelable: true });
      Object.defineProperty(released, "timeStamp", { value: 10_000 + (event.t ?? 0) });
      act(() => void window.dispatchEvent(released));
    };
    if (event.type === "down") down();
    else if (event.type === "up") up();
    else if (event.type === "click") {
      down();
      up();
    } else if (event.type === "move") fireEvent.pointerMove(pressed ? window : canvas, at);
    else {
      const focused = document.activeElement as HTMLElement | null;
      const handle = focused?.dataset.mapHandle ? focused : null;
      const key = event.key === "Space" ? " " : event.key!;
      if (key === "Tab") {
        const all = handles();
        const index = all.indexOf(handle as HTMLButtonElement);
        act(() => all[index < 0 ? (event.shift ? all.length - 1 : 0) : index + (event.shift ? -1 : 1)]?.focus());
      } else {
        fireEvent.keyDown(handle ?? canvas, { key, shiftKey: event.shift === true });
        if (handle?.dataset.mapHandle === "midpoint" && (key === "Enter" || key === " ")) fireEvent.click(handle, { detail: 0 });
      }
    }
  }
}

describe("shared map editing fixture", () => {
  it.each(editing.cases)("$name", async ({ tool, snap, overlays, selected, events, commands }) => {
    const { view, canvas, onAction } = await mount(tool, snap, overlays, selected);
    replay(view, canvas, events);
    const sent = onAction.mock.calls.map(([call]) => call).filter((call) => call.action === "drawFeature" || call.action === "editVertex");
    expect(sent.map((call) => call.action)).toEqual(commands.map((command) => command.name));
    sent.forEach((call, index) => {
      const { surfaceId: _surface, coordinates, lon, lat, ...args } = call.args as Record<string, unknown>;
      const { coordinates: places, lon: east, lat: north, ...expected } = commands[index].args as Record<string, unknown>;
      expect(args).toEqual(expected);
      const actual = coordinates === undefined ? [[lon, lat]] : (JSON.parse(coordinates as string) as number[][]);
      const wanted = (places ?? [[east, north]]) as number[][];
      expect(actual).toHaveLength(wanted.length);
      actual.forEach((place, at) => place.forEach((value, axis) => expect(value).toBeCloseTo(wanted[at][axis], 9)));
    });
  });
});

describe("shared map measure fixture", () => {
  const close = (actual: number, expected: number) => expect(Math.abs(actual - expected)).toBeLessThanOrEqual(Math.abs(expected) * measures.relativeTolerance);

  it("measures lengths and areas", () => {
    for (const { points, metres } of measures.lengths) close(pathLengthMetres(points as unknown as MapLonLat[]), metres);
    for (const { ring, squareMetres } of measures.areas) close(ringAreaSquareMetres(ring as unknown as MapLonLat[]), squareMetres);
  });

  it.each(["en", "de"] as const)("writes lengths, areas, scale bars and places in %s", (language) => {
    for (const row of measures.lengthTexts) expect(formatLength(row.metres, language)).toBe(row[language]);
    for (const row of measures.areaTexts) expect(formatArea(row.squareMetres, language)).toBe(row[language]);
    for (const row of measures.scaleBars) {
      const bar = scaleBar(row.metresPerPixel, row.maxPixels, language)!;
      close(bar.metres, row.metres);
      close(bar.widthPx, row.pixels);
      expect(bar.text).toBe(row[language]);
    }
    for (const row of measures.readouts) expect(formatCoordinate(row.lonLat as unknown as MapLonLat, language)).toBe(row[language]);
  });

  it.each(["en", "de"] as const)("names the legend and the handles in %s", async (language) => {
    const [track] = measures.handleNames;
    const places = [[1, -1], [2, -1], [2, -2]];
    const { view } = await mount("editVertices", true, { positions: [{ id: "p", coordinates: [places[0]] }], routes: [{ id: "r", label: track.label, coordinates: places }], regions: [{ id: "z", coordinates: places }] }, ["r"], language);
    expect([...view.container.querySelectorAll("[data-map-legend]")].map((row) => row.textContent)).toEqual(measures.legend.map((row) => row[language]));
    for (const row of measures.handleNames) expect(view.getByRole("button", { name: row[language] }).dataset.mapHandle).toBe(row.midpoint ? "midpoint" : "vertex");
  });

  it("reads the map centre while the keyboard drives and the pointer place otherwise", async () => {
    const { view, canvas } = await mount("select", true, {}, []);
    const readout = () => view.container.querySelector("[data-map-pointer-readout]")?.textContent;
    fireEvent.keyDown(canvas, { key: "ArrowLeft" });
    expect(readout()).toBe(formatCoordinate(unproject({ x: width / 2, y: height / 2 }), "en"));
    fireEvent.pointerMove(canvas, { clientX: 120, clientY: 80 });
    await act(async () => { await vi.advanceTimersByTimeAsync(100); });
    expect(readout()).toBe(formatCoordinate(unproject({ x: 120, y: 80 }), "en"));
  });
});
