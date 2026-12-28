/** 🧪️ `TiledMapHost` map editing: draw and measure tools, vertex editing, snapping, the scale bar and the always visible readouts, checked against d3-geo. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { geoArea, geoDistance, geoMercator } from "d3-geo";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { formatArea, formatCoordinate, formatLength, pathLengthMetres, ringAreaSquareMetres, scaleBar } from "../../📏️map-geodesy/🟦️.ts";
import { mercatorView } from "../../🔭️map-view/🟦️.ts";
import { createMapSnapIndex } from "../../🧲️map-snap/🟦️.ts";
import { mapVertexHandles } from "../../🔺️map-vertices/🟦️.ts";
import { parseMapEditing, parseMapOverlayIndex, type MapLonLat } from "../../📐️map-parsing/🟦️.ts";
import fixture from "../🧫️fixtures/🖊️editing/🔣️.json";
import classCases from "../🧫️fixtures/🗂️class-legend/🔣️.json";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const { camera, overlays, policy } = fixture;
const projection = geoMercator().center([camera.lon, camera.lat]).scale(camera.scale).translate([camera.width / 2, camera.height / 2]);
const placeAt = (point: number[]): MapLonLat => projection.invert!(point as [number, number]) as MapLonLat;
const screenOf = (at: number[]) => { const [x, y] = projection(at as [number, number])!; return { x, y }; };
const descriptor = (editing?: object) => JSON.stringify({ overlays, policy, ...(editing ? { editing } : {}) });
const MEAN = 6_371_008.8;

const near = (actual: MapLonLat | number[], expected: MapLonLat | number[]) => actual.forEach((value, index) => expect(value).toBeCloseTo(expected[index], 6));

describe("map editing modules", () => {
  it("measures lengths like d3-geo and formats them per language", () => {
    for (const { path, lengthMetres, en, de } of fixture.measures) {
      const reference = path.slice(1).reduce((sum, to, index) => sum + geoDistance(path[index] as [number, number], to as [number, number]) * MEAN, 0);
      const measured = pathLengthMetres(path as MapLonLat[]);
      expect(measured).toBeCloseTo(reference, 4);
      expect(measured).toBeCloseTo(lengthMetres, 0);
      expect([formatLength(measured, "en"), formatLength(measured, "de")]).toEqual([en, de]);
    }
  });

  it("measures areas within the planar-edge tolerance of d3-geo", () => {
    for (const { ring, en, de } of fixture.areas) {
      const area = ringAreaSquareMetres(ring as MapLonLat[]);
      const spherical = geoArea({ type: "Polygon", coordinates: [[...ring, ring[0]].reverse()] }) * 6_378_137 ** 2;
      expect(Math.abs(area - spherical) / spherical).toBeLessThan(5e-3);
      expect([formatArea(area, "en"), formatArea(area, "de")]).toEqual([en, de]);
    }
  });

  it("picks the longest round scale bar", () => {
    for (const { metresPerPixel, metres, en, de } of fixture.scaleBars) {
      const bar = scaleBar(metresPerPixel, 100, "en")!;
      expect([bar.metres, bar.text, scaleBar(metresPerPixel, 100, "de")!.text]).toEqual([metres, en, de]);
      expect(bar.widthPx).toBeLessThanOrEqual(100);
      expect(bar.widthPx).toBeGreaterThan(39);
    }
  });

  it("projects like d3-geo from two places the session reports", () => {
    const view = mercatorView(({ x, y }) => placeAt([x, y]), camera.width, camera.height)!;
    for (const at of Object.values(overlays).flatMap((rows) => rows.flatMap((row) => row.coordinates))) {
      const [{ x, y }, expected] = [view.project(at as unknown as MapLonLat), screenOf(at)];
      expect(x).toBeCloseTo(expected.x, 6);
      expect(y).toBeCloseTo(expected.y, 6);
    }
  });

  it("snaps within 10 px only", () => {
    const snap = createMapSnapIndex(Object.values(overlays).flat() as unknown as { coordinates: MapLonLat[] }[]);
    for (const { point, vertex } of fixture.snaps) expect(snap({ x: point[0], y: point[1] }, screenOf)?.at ?? null).toEqual(vertex);
  });

  it("keeps geometry and style in the overlay index and reads the editing member", () => {
    const { shapes } = parseMapOverlayIndex(descriptor());
    expect(shapes.find((shape) => shape.id === "region-1")).toEqual({ layerId: "regions", id: "region-1", label: "Park", coordinates: overlays.regions[0].coordinates, color: "#336699", width: 2, opacity: 0.5 });
    for (const { collection, vertices, midpoints } of fixture.handles) {
      const handles = mapVertexHandles(shapes.find((shape) => shape.layerId === collection)!);
      expect(handles.filter((handle) => handle.kind === "vertex").map((handle) => handle.index)).toEqual(vertices);
      expect(handles.filter((handle) => handle.kind === "midpoint").map((handle) => handle.index)).toEqual(midpoints);
    }
    expect(parseMapEditing(descriptor())).toEqual({ tool: "select", snap: true });
    expect(parseMapEditing(descriptor({ tool: "measure", snap: false }))).toEqual({ tool: "measure", snap: false });
  });
});

const disposals: (() => void)[] = [];
afterEach(() => {
  cleanup();
  disposals.splice(0).forEach((dispose) => dispose());
  vi.restoreAllMocks();
  vi.useRealTimers();
  createMapSession.mockReset();
});

function sceneNode(tool: string, patch: Partial<NonNullable<UiComponentSceneNode["tiledMap"]>> = {}): UiComponentSceneNode {
  return {
    type: "componentScene",
    controllerId: "controller",
    surfaceId: "surface",
    componentKind: "tiled-map",
    tiledMap: {
      mapDescriptorJson: descriptor({ tool, snap: true }),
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
      ...patch,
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
    lonLatAtScreenJson: (x: number, y: number) => JSON.stringify(placeAt([x, y])),
    free: vi.fn(),
  };
}

async function mount(node: UiComponentSceneNode, locale: "en" | "de" = "en") {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(camera.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(camera.height);
  const session = stubSession();
  createMapSession.mockResolvedValue(session);
  const language = createShellI18nInstance(locale);
  disposals.push(() => disposeShellI18nInstance(language));
  const onAction = vi.fn();
  const element = (next: UiComponentSceneNode) => <UiI18nProvider instance={language}><TiledMapHost node={next} onAction={onAction} /></UiI18nProvider>;
  const view = render(element(node));
  const settle = async () => { await act(async () => { await vi.advanceTimersByTimeAsync(100); }); };
  await settle();
  const sent = (action: string) => onAction.mock.calls.map(([call]) => call).filter((call) => call.action === action).map((call) => call.args);
  const canvas = view.container.querySelector("canvas")!;
  const pointer = ([clientX, clientY]: number[], extra = {}) => ({ pointerId: 1, pointerType: "mouse", button: 0, clientX, clientY, ...extra });
  const click = (point: number[], extra = {}) => { fireEvent.pointerDown(canvas, pointer(point, extra)); fireEvent.pointerUp(window, pointer(point, extra)); };
  const handle = (kind: string, index: number) => view.container.querySelector<HTMLButtonElement>(`[data-map-handle="${kind}"][data-map-handle-index="${index}"]`)!;
  const drawn = () => sent("drawFeature").map((args) => ({ collection: args.collection, coordinates: JSON.parse(args.coordinates as string) as MapLonLat[] }));
  return { view, session, onAction, sent, settle, canvas, pointer, click, handle, drawn, update: (next: UiComponentSceneNode) => view.rerender(element(next)) };
}

describe("drawing on the map", () => {
  it("adds clicked vertices, previews the line to the pointer and commits on Enter", async () => {
    const { canvas, view, click, drawn, sent, settle } = await mount(sceneNode("drawLine"));
    click([100, 100]);
    fireEvent.pointerMove(view.container.querySelector("canvas")!, { clientX: 150, clientY: 120 });
    await settle();
    expect(view.container.querySelector("[data-map-draft]")?.getAttribute("points")?.split(" ")).toHaveLength(2);
    click([150, 120]);
    expect(drawn()).toEqual([]);
    expect(fireEvent.keyDown(canvas, { key: "Enter" })).toBe(false);
    expect(drawn()).toHaveLength(1);
    expect(drawn()[0].collection).toBe("routes");
    [[100, 100], [150, 120]].forEach((point, index) => near(drawn()[0].coordinates[index], placeAt(point)));
    expect(sent("interactionSelect")).toEqual([]);
    expect(sent("clearSelection")).toEqual([]);
  });

  it("snaps to an existing vertex unless Alt is held", async () => {
    const { click, drawn } = await mount(sceneNode("drawPoint"));
    click([204, 153]);
    click([204, 153], { altKey: true });
    near(drawn()[0].coordinates[0], [8.5, 47.4]);
    near(drawn()[1].coordinates[0], placeAt([204, 153]));
  });

  it("places a vertex at the crosshair with Space, removes it with Backspace and lets Escape through afterwards", async () => {
    const { canvas, drawn } = await mount(sceneNode("drawPoint"));
    fireEvent.keyDown(canvas, { key: " " });
    near(drawn()[0].coordinates[0], [8.5, 47.4]);
    cleanup();
    const line = await mount(sceneNode("drawLine"));
    fireEvent.keyDown(line.canvas, { key: " " });
    expect(line.view.container.querySelectorAll("[data-map-draft-vertex]")).toHaveLength(1);
    fireEvent.keyDown(line.canvas, { key: "Backspace" });
    expect(line.view.container.querySelectorAll("[data-map-draft-vertex]")).toHaveLength(0);
    expect(fireEvent.keyDown(line.canvas, { key: "Escape" })).toBe(true);
  });

  it("places a vertex on a touch tap and closes a polygon on its first vertex", async () => {
    const { canvas, pointer, drawn, sent } = await mount(sceneNode("drawPolygon"));
    for (const point of [[100, 100], [160, 100], [160, 160], [103, 102]]) {
      fireEvent.pointerDown(canvas, pointer(point, { pointerType: "touch" }));
      fireEvent.pointerUp(window, pointer(point, { pointerType: "touch" }));
    }
    expect(drawn().map((draw) => [draw.collection, draw.coordinates.length])).toEqual([["regions", 3]]);
    expect(sent("interactionSelect")).toEqual([]);
  });

  it("pans with a left drag instead of placing a vertex", async () => {
    const { canvas, pointer, session, view, drawn } = await mount(sceneNode("drawPoint"));
    fireEvent.pointerDown(canvas, pointer([100, 100]));
    fireEvent.pointerMove(window, pointer([140, 100]));
    fireEvent.pointerUp(window, pointer([140, 100]));
    expect(session.pointerDownScreen).toHaveBeenCalledWith(100, 100, 1);
    expect(session.pointerUpScreen).toHaveBeenCalledWith(140, 100);
    expect(drawn()).toEqual([]);
    expect(view.container.querySelector("[data-map-draft-vertex]")).toBeNull();
  });
});

describe("editing vertices", () => {
  const node = () => sceneNode("editVertices", { selectionJson: JSON.stringify({ routes: ["route-1"] }) });
  const route = overlays.routes[0].coordinates;
  const edit = { surfaceId: "surface", collection: "routes", featureId: "route-1" };

  it("drags a vertex and a midpoint, previewing and sending one command on release", async () => {
    const { view, handle, pointer, sent } = await mount(node());
    const from = screenOf(route[1]);
    fireEvent.pointerDown(handle("vertex", 1), pointer([from.x, from.y]));
    fireEvent.pointerMove(window, pointer([300, 40]));
    expect(view.container.querySelector("[data-map-vertex-preview]")).not.toBeNull();
    expect(sent("editVertex")).toEqual([]);
    fireEvent.pointerUp(window, pointer([300, 40]));
    const [move] = sent("editVertex");
    expect(move).toMatchObject({ ...edit, operation: "move", index: 1 });
    near([move.lon as number, move.lat as number], placeAt([300, 40]));
    fireEvent.pointerDown(handle("midpoint", 2), pointer([0, 0]));
    fireEvent.pointerMove(window, pointer([320, 90]));
    fireEvent.pointerUp(window, pointer([320, 90]));
    expect(sent("editVertex")[1]).toMatchObject({ ...edit, operation: "insert", index: 2 });
  });

  it("cancels a drag on Escape", async () => {
    const { handle, pointer, sent, view } = await mount(node());
    fireEvent.pointerDown(handle("vertex", 0), pointer([0, 0]));
    fireEvent.pointerMove(window, pointer([50, 50]));
    fireEvent.keyDown(handle("vertex", 0), { key: "Escape" });
    fireEvent.pointerUp(window, pointer([50, 50]));
    expect(sent("editVertex")).toEqual([]);
    expect(view.container.querySelector("[data-map-vertex-preview]")).toBeNull();
  });

  it("nudges by 1 px and 10 px, deletes and inserts from the keyboard with named handles", async () => {
    const { handle, sent, view } = await mount(node());
    expect(view.getByRole("button", { name: "Vertex 2 of Track" })).toBe(handle("vertex", 1));
    expect(view.getByRole("button", { name: "Insert vertex after 1 of Track" })).toBe(handle("midpoint", 1));
    fireEvent.keyDown(handle("vertex", 1), { key: "ArrowRight" });
    fireEvent.keyDown(handle("vertex", 1), { key: "ArrowRight", shiftKey: true });
    const origin = screenOf(route[1]);
    const moves = sent("editVertex");
    near([moves[0].lon as number, moves[0].lat as number], placeAt([origin.x + 1, origin.y]));
    near([moves[1].lon as number, moves[1].lat as number], placeAt([origin.x + 11, origin.y]));
    fireEvent.keyDown(handle("vertex", 1), { key: "Delete" });
    expect(sent("editVertex")[2]).toMatchObject({ ...edit, operation: "delete", index: 1 });
    fireEvent.click(handle("midpoint", 1), { detail: 0 });
    expect(sent("editVertex")[3]).toMatchObject({ ...edit, operation: "insert", index: 1 });
  });

  it("selects as usual while nothing editable is selected", async () => {
    const { view, click, sent } = await mount(sceneNode("editVertices"));
    expect(view.container.querySelector("[data-map-handle]")).toBeNull();
    click([10, 10]);
    expect(sent("clearSelection")).toHaveLength(1);
  });
});

describe("measuring and readouts", () => {
  it.each(["en", "de"] as const)("shows running length and area in %s without writing the document", async (locale) => {
    const { canvas, click, view, onAction } = await mount(sceneNode("measure"), locale);
    const points = [[100, 100], [160, 100], [160, 160]];
    points.forEach((point) => click(point));
    const ring = points.map(placeAt);
    const text = view.container.querySelector("[data-map-measure]")!.textContent!;
    expect(text).toContain(formatLength(pathLengthMetres(ring), locale));
    expect(text).toContain(formatArea(ringAreaSquareMetres(ring), locale));
    expect(view.container.querySelector("[data-map-draft-status]")!.textContent).toContain(locale === "de" ? "Länge" : "Length");
    fireEvent.keyDown(canvas, { key: "Escape" });
    expect(view.container.querySelector("[data-map-measure]")).toBeNull();
    expect(onAction.mock.calls.map(([call]) => call.action)).not.toContain("drawFeature");
  });

  it("always shows the legend of visible layers, the scale bar and the pointer place", async () => {
    const { canvas, view, settle } = await mount(sceneNode("select", { layerVisibilityJson: '{"positions":false}' }), "de");
    expect([...view.container.querySelectorAll("[data-map-legend]")].map((row) => row.textContent)).toEqual(["Routen", "Gebiete"]);
    const metresPerPixel = (geoDistance(placeAt([150, 150]), placeAt([250, 150])) * MEAN) / 100;
    expect(view.container.querySelector("[data-map-scale-bar]")!.textContent).toBe(scaleBar(metresPerPixel, 100, "de")!.text);
    fireEvent.pointerMove(canvas, { clientX: 120, clientY: 80 });
    await settle();
    const [lon, lat] = placeAt([120, 80]);
    expect(view.container.querySelector("[data-map-pointer-readout]")!.textContent).toBe(formatCoordinate([lon, lat], "de"));
  });
});

describe("reordering the overlay layers", () => {
  const rows = (container: HTMLElement) => [...container.querySelectorAll("[data-map-legend]")].map((row) => row.getAttribute("data-map-legend"));
  const move = (container: HTMLElement, id: string, direction: string) => container.querySelector<HTMLButtonElement>(`[data-map-layer="${id}"][data-map-layer-move="${direction}"]`)!;
  const reorderable = (order: readonly string[]) => JSON.stringify({ overlays, policy: { ...policy, overlays: order.map((id) => policy.overlays.find((layer) => layer.id === id)!) }, reorderLayers: true });

  it("lists the top layer first and follows the order the policy declares", async () => {
    const declared = policy.overlays.map((layer) => layer.id);
    const { view, settle, update } = await mount(sceneNode("select", { mapDescriptorJson: reorderable(declared) }));
    expect(rows(view.container)).toEqual([...declared].reverse());
    update(sceneNode("select", { mapDescriptorJson: reorderable([...declared].reverse()) }));
    await settle();
    expect(rows(view.container)).toEqual(declared);
  });

  it("moves a layer with its buttons and with Alt and the arrow keys, but never past an end", async () => {
    const declared = policy.overlays.map((layer) => layer.id);
    const [top, bottom] = [declared.at(-1)!, declared[0]];
    const { view, sent } = await mount(sceneNode("select", { mapDescriptorJson: reorderable(declared) }));
    fireEvent.click(move(view.container, top, "down"));
    fireEvent.keyDown(move(view.container, bottom, "up"), { key: "ArrowUp", altKey: true });
    fireEvent.click(move(view.container, top, "up"));
    fireEvent.keyDown(move(view.container, bottom, "down"), { key: "ArrowDown", altKey: true });
    expect(sent("moveLayer")).toMatchObject([{ layerId: top, direction: "down" }, { layerId: bottom, direction: "up" }]);
    expect(move(view.container, top, "up").getAttribute("aria-disabled")).toBe("true");
    expect(move(view.container, top, "down").getAttribute("aria-label")).toBeTruthy();
  });

  it("offers no move buttons to a map that does not take the command", async () => {
    const { view } = await mount(sceneNode("select"));
    expect(view.container.querySelector("[data-map-layer-move]")).toBeNull();
  });
});

describe("the class legend", () => {
  const word = { en: { range: (min: string, max: string) => `${min} to ${max}`, yes: "Yes", no: "No" }, de: { range: (min: string, max: string) => `${min} bis ${max}`, yes: "Ja", no: "Nein" } };

  it.each(["en", "de"] as const)("lists every class of the neutral cases as an accessible list in %s", async (locale) => {
    const write = (value: unknown) => (typeof value === "number" ? value.toLocaleString(locale, { maximumFractionDigits: 6 }) : typeof value === "boolean" ? (value ? word[locale].yes : word[locale].no) : String(value));
    for (const entry of classCases.cases) {
      const legend = entry.legend as { attribute: string; rows: { color: string; min?: number; max?: number; values?: unknown[] }[] } | null;
      const { view } = await mount(sceneNode("select", { mapDescriptorJson: JSON.stringify({ overlays, policy, ...(legend ? { classes: legend } : {}) }) }), locale);
      const list = view.container.querySelector("[data-map-classes]");
      if (!legend) expect(list, entry.name).toBeNull();
      else {
        expect(document.getElementById(list!.getAttribute("aria-labelledby")!)!.textContent).toBe(legend.attribute);
        expect([...list!.querySelectorAll("li")].map((row) => row.textContent), entry.name).toEqual(legend.rows.map((row) => row.values?.map(write).join(", ") ?? (row.min === row.max ? write(row.min) : word[locale].range(write(row.min), write(row.max)))));
        expect(list!.closest("details")).not.toBeNull();
      }
      view.unmount();
    }
  });
});
