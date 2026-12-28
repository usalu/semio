/** 🧪️ `TiledMapHost` map editing: draw and measure tools, vertex editing, snapping, the scale bar and the always visible readouts, checked against d3-geo. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import menuCase from "../🧫️fixtures/window-menu.json";
import type { ComponentSceneHostProps, ContextMenuItemSpec, UiComponentSceneNode } from "@semio-tech/framework";
import { geoArea, geoDistance, geoMercator } from "d3-geo";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { formatArea, formatCoordinate, formatLength, pathLengthMetres, ringAreaSquareMetres, scaleBar } from "../../📏️map-geodesy/🟦️.ts";
import { mercatorView } from "../../🔭️map-view/🟦️.ts";
import { createMapSnapIndex } from "../../🧲️map-snap/🟦️.ts";
import { mapVertexHandles } from "../../🔺️map-vertices/🟦️.ts";
import { parseMapEditing, parseMapOverlayIndex, type MapLonLat } from "../../📐️map-parsing/🟦️.ts";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createVersionedRegisterV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { inputBarrierForRootV1 } from "../../../🚦️input-order/🟦️.ts";
import { windowInputReadersV1 } from "../../../🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { beginActiveInput, WindowActiveUtilityContext, WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import mapWindow from "../🧫️fixtures/window-utility.json";
import fixture from "../🧫️fixtures/🖊️editing/🔣️.json";
import classCases from "../🧫️fixtures/🗂️class-legend/🔣️.json";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const { camera, overlays, policy } = fixture;
const projection = geoMercator().center([camera.lon, camera.lat]).scale(camera.scale).translate([camera.width / 2, camera.height / 2]);
function pair(values: readonly number[]): [number, number] {
  if (values.length !== 2 || !values.every(Number.isFinite)) throw new Error("Invalid coordinate pair");
  return [values[0]!, values[1]!];
}

const placeAt = (point: number[]) => projection.invert!(pair(point))!;
const screenOf = (at: readonly number[]) => { const [x, y] = projection(pair(at))!; return { x, y }; };
const descriptor = (editing?: object) => JSON.stringify({ overlays, policy, ...(editing ? { editing } : {}) });
const MEAN = 6_371_008.8;

const near = (actual: MapLonLat | number[], expected: MapLonLat | number[]) => actual.forEach((value, index) => expect(value).toBeCloseTo(expected[index], 6));

describe("map editing modules", () => {
  it("measures lengths like d3-geo and formats them per language", () => {
    for (const { path, lengthMetres, en, de } of fixture.measures) {
      const reference = path.slice(1).reduce((sum, to, index) => sum + geoDistance(pair(path[index]!), pair(to)) * MEAN, 0);
      const measured = pathLengthMetres(path.map(pair));
      expect(measured).toBeCloseTo(reference, 4);
      expect(measured).toBeCloseTo(lengthMetres, 0);
      expect([formatLength(measured, "en"), formatLength(measured, "de")]).toEqual([en, de]);
    }
  });

  it("measures areas within the planar-edge tolerance of d3-geo", () => {
    for (const { ring, en, de } of fixture.areas) {
      const area = ringAreaSquareMetres(ring.map(pair));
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

function mapOwner(utility: string | null, tool = createVersionedRegisterV1<string | null>(null), scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" })) {
  const cell = createVersionedRegisterV1<string | null>(utility);
  const readers = windowInputReadersV1(cell, tool);
  return { scope, cell, value: { surfaceId: "surface", utilityId: undefined, read: readers.readWindowUtility, readTool: readers.readTool } };
}

async function mount(node: UiComponentSceneNode, locale: "en" | "de" = "en", owner?: ReturnType<typeof mapOwner>, requestContextMenu?: ComponentSceneHostProps["requestContextMenu"]) {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(camera.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(camera.height);
  const session = stubSession();
  createMapSession.mockResolvedValue(session);
  const language = createShellI18nInstance(locale);
  disposals.push(() => disposeShellI18nInstance(language));
  const onAction = vi.fn();
  const element = (next: UiComponentSceneNode) => <UiI18nProvider instance={language}><WindowInstanceIdContext.Provider value={requestContextMenu ? menuCase.window : null}><TiledMapHost node={next} onAction={onAction} requestContextMenu={requestContextMenu} /></WindowInstanceIdContext.Provider></UiI18nProvider>;
  const pane = (next: UiComponentSceneNode) => owner ? <ShellScopeProvider scope={owner.scope}><WindowActiveUtilityContext.Provider value={owner.value}>{element(next)}</WindowActiveUtilityContext.Provider></ShellScopeProvider> : element(next);
  const view = render(pane(node));
  const settle = async () => { await act(async () => { await vi.advanceTimersByTimeAsync(100); }); };
  await settle();
  const sent = (action: string) => onAction.mock.calls.map(([call]) => call).filter((call) => call.action === action).map((call) => call.args);
  const canvas = view.container.querySelector("canvas")!;
  const pointer = ([clientX, clientY]: number[], extra = {}) => ({ pointerId: 1, pointerType: "mouse", button: 0, clientX, clientY, ...extra });
  const click = (point: number[], extra = {}) => { fireEvent.pointerDown(canvas, pointer(point, extra)); fireEvent.pointerUp(window, pointer(point, extra)); };
  const handle = (kind: string, index: number) => view.container.querySelector<HTMLButtonElement>(`[data-map-handle="${kind}"][data-map-handle-index="${index}"]`)!;
  const drawn = () => sent("drawFeature").map((args) => ({ collection: args.collection, coordinates: JSON.parse(args.coordinates as string) as MapLonLat[] }));
  return { view, session, onAction, sent, settle, canvas, pointer, click, handle, drawn, update: (next: UiComponentSceneNode) => view.rerender(pane(next)) };
}

describe("window utility and contact ownership", () => {
  it("uses the current choice for pointer, marquee and keyboard help without waiting for the scene", async () => {
    const owner = mapOwner("select");
    const { canvas, session, pointer } = await mount(sceneNode("drawLine"), "en", owner);
    const polygon = vi.fn(() => "{}");
    Object.assign(session, { featuresInPolygonJson: polygon, featuresInRectJson: vi.fn(() => "{}") });
    for (const { utility, tool, method, draws } of mapWindow.choices) {
      act(() => { owner.cell.write(utility, null); });
      expect(canvas.dataset.mapTool).toBe(tool);
      expect(canvas.dataset.selectionMethod).toBe(method);
      expect(canvas.getAttribute("aria-keyshortcuts")!.includes("Backspace")).toBe(draws);
      if (method !== "lasso") continue;
      const [start, ...path] = mapWindow.path;
      fireEvent.pointerDown(canvas, pointer(start!));
      for (const step of path.slice(0, -1)) fireEvent.pointerMove(canvas, pointer(step));
      fireEvent.pointerUp(canvas, pointer(path.at(-1)!));
      expect(polygon).toHaveBeenCalledOnce();
    }
  });

  it("holds the original pane while another pane can draw and the app tool changes", async () => {
    const tool = createVersionedRegisterV1<string | null>(null);
    const left = mapOwner("select", tool);
    const right = mapOwner("drawPoint", tool, left.scope);
    const a = await mount(sceneNode("select"), "en", left);
    const b = await mount(sceneNode("select"), "en", right);
    const end = beginActiveInput(left.cell);
    let resolve!: (outcome: { kind: string }) => void;
    const command = new Promise<{ kind: string }>(done => { resolve = done; });
    inputBarrierForRootV1(left.scope.rootRef).track("setActiveUtility", "user", command);
    a.canvas.setPointerCapture = vi.fn(() => { throw new DOMException("Released pointer", "NotFoundError"); });
    const press = a.pointer(mapWindow.point, { pointerId: 7 });
    fireEvent.pointerDown(a.canvas, press);
    fireEvent.pointerUp(a.canvas, press);
    expect(a.sent("clearSelection")).toEqual([]);
    act(() => { tool.write("measure", null); });
    b.click(mapWindow.sibling);
    expect(b.drawn()).toHaveLength(1);
    expect(a.drawn()).toEqual([]);
    await act(async () => { left.cell.write("drawPoint", null); end(); resolve({ kind: "applied" }); await command; });
    await a.settle();
    expect(a.drawn()).toHaveLength(1);
    expect(a.canvas.setPointerCapture).toHaveBeenCalledWith(7);
    near(a.drawn()[0].coordinates[0], placeAt(mapWindow.point));
    expect(b.drawn()).toHaveLength(1);
  });

  it.each(["pointerUp", "pointerCancel"] as const)("ignores another pane's %s and idle hover", async kind => {
    const a = await mount(sceneNode("drawPoint"));
    const b = await mount(sceneNode("select"));
    const first = a.pointer(mapWindow.point, { pointerId: 7 });
    const second = b.pointer(mapWindow.sibling, { pointerId: 8 });
    b.session.hitTestFeatureJson.mockClear();
    fireEvent.pointerMove(a.canvas, first);
    await a.settle();
    expect(b.session.hitTestFeatureJson).not.toHaveBeenCalled();
    fireEvent.pointerDown(a.canvas, first);
    fireEvent[kind](b.canvas, second);
    expect(a.drawn()).toEqual([]);
    fireEvent.pointerUp(a.canvas, first);
    expect(a.drawn()).toHaveLength(1);
  });

  it.each(["mouse", "touch"])("withdraws a captured %s selection before drawing with a new utility", async pointerType => {
    const owner = mapOwner("select");
    const { canvas, pointer, drawn, sent } = await mount(sceneNode("drawPoint"), "en", owner);
    const first = pointer(mapWindow.point, { pointerType, pointerId: 7 });
    canvas.hasPointerCapture = id => id === 7;
    canvas.releasePointerCapture = vi.fn();
    fireEvent.pointerDown(canvas, first);
    act(() => { owner.cell.write("drawPoint", null); });
    expect(canvas.releasePointerCapture).toHaveBeenCalledWith(7);
    fireEvent.pointerUp(canvas, first);
    expect(drawn()).toEqual([]);
    expect(sent("clearSelection")).toEqual([]);
    const next = pointer(mapWindow.sibling, { pointerId: 8 });
    fireEvent.pointerDown(canvas, next);
    fireEvent.pointerUp(canvas, next);
    expect(drawn()).toHaveLength(1);
  });
});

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

  it("drops a vertex drag when another controller replaces the map", async () => {
    const { handle, pointer, sent, update, settle } = await mount(node());
    fireEvent.pointerDown(handle("vertex", 0), pointer([0, 0]));
    fireEvent.pointerMove(window, pointer(mapWindow.point));
    update({ ...node(), controllerId: "replacement" });
    await settle();
    fireEvent.pointerUp(window, pointer(mapWindow.point));
    expect(sent("editVertex")).toEqual([]);
  });

  it("does not cancel a drag on a touch in another window", async () => {
    const first = await mount(node());
    const second = await mount(sceneNode("select"));
    fireEvent.pointerDown(first.handle("vertex", 0), first.pointer([0, 0]));
    fireEvent.pointerMove(window, first.pointer(mapWindow.point));
    const other = second.pointer(mapWindow.sibling, { pointerType: "touch", pointerId: 2 });
    fireEvent.pointerDown(second.canvas, other);
    fireEvent.pointerUp(second.canvas, other);
    fireEvent.pointerUp(window, first.pointer(mapWindow.point));
    expect(first.sent("editVertex")).toHaveLength(1);
    expect(second.sent("editVertex")).toEqual([]);
  });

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

it("addresses map menus to their window and discards overtaken and dismissed replies", async () => {
  const replies: ((items: ContextMenuItemSpec[]) => void)[] = [];
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(() => new Promise(resolve => replies.push(resolve)));
  const { canvas, settle, view, sent } = await mount(sceneNode("select"), "en", undefined, request);
  const open = () => fireEvent.contextMenu(canvas, menuCase.opening);
  const reply = async (index: number, label: string) => {
    await act(async () => replies[index]!([{ id: label, label, action: "inspect", args: menuCase.supplied }]));
    await settle();
  };
  open();
  expect(request.mock.calls[0]?.[0].windowInstanceId).toBe(menuCase.window);
  fireEvent.keyDown(canvas, { key: "Escape" });
  await reply(0, menuCase.obsolete);
  expect(document.body.textContent).not.toContain(menuCase.obsolete);
  open();
  fireEvent.pointerDown(canvas, menuCase.opening);
  fireEvent.pointerUp(canvas, menuCase.opening);
  await reply(1, menuCase.obsolete);
  expect(document.body.textContent).not.toContain(menuCase.obsolete);
  open();
  fireEvent.contextMenu(canvas, menuCase.next);
  await reply(3, menuCase.current);
  await reply(2, menuCase.obsolete);
  fireEvent.click(view.getByText(menuCase.current));
  expect(sent("inspect")).toEqual([menuCase.expected]);
  expect(document.body.textContent).not.toContain(menuCase.obsolete);
});
