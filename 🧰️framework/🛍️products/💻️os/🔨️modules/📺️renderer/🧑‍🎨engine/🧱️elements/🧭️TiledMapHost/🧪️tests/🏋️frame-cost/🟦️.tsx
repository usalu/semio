/** 🏋️ `TiledMapHost` React frame cost with ten thousand generated overlay features: a timing report per frame kind, checks that no frame reparses the descriptor and that indexed snapping equals a linear scan and d3-quadtree. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { geoMercator } from "d3-geo";
import { quadtree } from "d3-quadtree";
import { afterAll, afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { createMapSnapIndex } from "../../🧲️map-snap/🟦️.ts";
import { parseMapOverlayIndex, type MapLonLat } from "../../📐️map-parsing/🟦️.ts";
import spec from "../🧫️fixtures/🏋️frame-cost/🔣️.json";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const { camera, extent } = spec;

function generate() {
  let state = spec.random.seed;
  const random = () => (state = (state * spec.random.multiplier) % spec.random.modulus) / spec.random.modulus;
  const place = () => [camera.lon + (random() - 0.5) * extent.lon, camera.lat + (random() - 0.5) * extent.lat];
  const walk = (vertices: number, step: number) => {
    const rows = [place()];
    while (rows.length < vertices) rows.push([rows.at(-1)![0] + (random() - 0.5) * step, rows.at(-1)![1] + (random() - 0.5) * step]);
    return rows;
  };
  return {
    overlays: {
      positions: Array.from({ length: spec.points }, (_, index) => ({ id: `p-${index}`, label: `Point ${index}`, coordinates: [place()] })),
      routes: Array.from({ length: spec.routes.count }, (_, index) => ({ id: `r-${index}`, label: `Route ${index}`, coordinates: walk(spec.routes.vertices, spec.routes.step) })),
      regions: Array.from({ length: spec.regions.count }, (_, index) => ({ id: `z-${index}`, label: `Region ${index}`, coordinates: walk(spec.regions.vertices, spec.regions.step) })),
    },
    policy: { overlays: [{ id: "regions", geometry: "area", granularity: "regions" }, { id: "routes", geometry: "line", granularity: "routes" }, { id: "positions", geometry: "point", granularity: "positions" }] },
  };
}

const { overlays, policy } = generate();
const descriptors = new Map(["select", "drawLine", "editVertices"].map((tool) => [tool, JSON.stringify({ overlays, policy, editing: { tool, snap: true } })]));
const projection = geoMercator().center([camera.lon, camera.lat]).scale(camera.scale).translate([camera.width / 2, camera.height / 2]);
const hrtime = process.hrtime.bigint.bind(process.hrtime);
const now = () => Number(hrtime()) / 1e6;
const median = (rows: number[]) => [...rows].sort((a, b) => a - b)[rows.length >> 1];
const report: Record<string, string> = {};
const record = (name: string, rows: number[]) => { report[name] = `${median(rows).toFixed(2)} ms`; };
afterAll(() => console.log(`frame cost, median of ${spec.frames}\n${Object.entries(report).map(([name, value]) => `  ${name}: ${value}`).join("\n")}`));

const disposals: (() => void)[] = [];
afterEach(() => {
  cleanup();
  disposals.splice(0).forEach((dispose) => dispose());
  vi.restoreAllMocks();
  vi.useRealTimers();
  createMapSession.mockReset();
});

async function mount(tool: string, patch: Partial<NonNullable<UiComponentSceneNode["tiledMap"]>> = {}) {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(camera.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(camera.height);
  const pan = { x: 0 };
  const idle = () => vi.fn();
  const session = {
    attachCanvas: vi.fn(async () => {}), attachCanvas2d: idle(), setSize: idle(), reclampCamera: idle(), renderFrame: idle(), setCamera: idle(), frameCamera: idle(), fitWorldCamera: idle(),
    cameraJson: () => `{"x":${pan.x},"y":0,"zoom":2}`, cameraLimitsJson: () => '{"min":0.05,"max":64}',
    pointerDownScreen: idle(), pointerMoveScreen: idle(), pointerUpScreen: idle(), syncMapJson: idle(), wheelScreen: () => { pan.x += 1; },
    visibleVectorTilesJson: () => "[]", visibleVectorTilesRevision: () => 1, prefetchVectorTilesJson: () => "[]",
    setRenderMode: idle(), setVectorStyle: idle(), setLodMode: idle(), setLayerVisibilityJson: idle(), setLayerStrokeScaleJson: idle(),
    syncInteraction: idle(), setMapThemeJson: idle(), rendererReady: () => true, hitTestFeatureJson: () => "null",
    featureScreenJson: () => '{"x":10,"y":20}',
    lonLatAtScreenJson: (x: number, y: number) => JSON.stringify(projection.invert!([x + pan.x, y])),
    free: idle(),
  };
  createMapSession.mockResolvedValue(session);
  const language = createShellI18nInstance("en");
  disposals.push(() => disposeShellI18nInstance(language));
  const onAction = vi.fn();
  const scene = { mapDescriptorJson: descriptors.get(tool)!, cameraJson: '{"x":0,"y":0,"zoom":2}', renderMode: "vector", vectorStyle: "default", lodMode: "automatic", tileUrlTemplate: "/tiles/{z}/{x}/{y}.png", vectorTileUrlTemplate: "/tiles/{z}/{x}/{y}.pbf", layerVisibilityJson: "{}", layerStrokeScaleJson: "{}", selectionJson: "{}", hoverJson: "null", selectionMethod: "rectangle", selectionMode: "feature", ...patch };
  const element = (next: Partial<typeof scene>) => <UiI18nProvider instance={language}><TiledMapHost node={{ type: "componentScene", controllerId: "controller", surfaceId: "surface", componentKind: "tiled-map", tiledMap: { ...scene, ...next } }} onAction={onAction} /></UiI18nProvider>;
  const start = now();
  const view = render(element({}));
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  record(`mount (${tool})`, [now() - start]);
  const canvas = view.container.querySelector("canvas")!;
  const frames = async (name: string, step: (frame: number) => void) => {
    const rows: number[] = [];
    for (let frame = 0; frame < spec.frames; frame += 1) {
      const from = now();
      step(frame);
      await act(async () => { await vi.advanceTimersByTimeAsync(20); });
      rows.push(now() - from);
    }
    record(name, rows);
  };
  return { view, canvas, frames, update: (next: Partial<typeof scene>) => view.rerender(element(next)) };
}

const hover = (canvas: HTMLElement, frame: number) => fireEvent.pointerMove(canvas, { pointerId: 1, pointerType: "mouse", clientX: 100 + frame * 17, clientY: 120 + frame * 11 });

function descriptorParses(tool: string) {
  const parse = JSON.parse.bind(JSON);
  const seen = { count: 0 };
  vi.spyOn(JSON, "parse").mockImplementation((text: string, reviver?: (key: string, value: unknown) => unknown) => {
    if (text.length === descriptors.get(tool)!.length) seen.count += 1;
    return parse(text, reviver);
  });
  return seen;
}

describe("frame cost with ten thousand overlay features", () => {
  it("parses the descriptor", () => {
    const rows = [0, 1, 2].map((run) => { const text = `${descriptors.get("select")!}${" ".repeat(run + 1)}`; const from = now(); parseMapOverlayIndex(text); return now() - from; });
    record("parse overlay index", rows);
  });

  it("snaps to the same vertex through the index, a linear scan and d3-quadtree", () => {
    const { shapes } = parseMapOverlayIndex(descriptors.get("select")!);
    const project = ([lon, lat]: MapLonLat) => { const [x, y] = projection([lon, lat])!; return { x, y }; };
    const vertices = shapes.flatMap((shape) => shape.coordinates.map((at, index) => ({ at, shape, index })));
    let start = now();
    const snap = createMapSnapIndex(shapes);
    record("snap index build (once per edit)", [now() - start]);
    const tree = quadtree<{ x: number; y: number; at: MapLonLat }>().x((row) => row.x).y((row) => row.y).addAll(vertices.map(({ at }) => ({ ...project(at), at })));
    const times = { scan: [] as number[], index: [] as number[] };
    let state = spec.random.seed;
    const random = () => (state = (state * spec.random.multiplier) % spec.random.modulus) / spec.random.modulus;
    let hits = 0;
    for (let query = 0; query < spec.snap.queries; query += 1) {
      const near = vertices[Math.floor(random() * vertices.length)];
      const from = project(near.at);
      const spread = query % 2 ? 6 : 60;
      const point = { x: from.x + (random() - 0.5) * spread, y: from.y + (random() - 0.5) * spread };
      const skip = query % 3 === 0 ? (shape: (typeof shapes)[number], index: number) => shape.id === near.shape.id && index === near.index : undefined;
      start = now();
      let expected: MapLonLat | null = null;
      let best = Infinity;
      for (const { at, shape, index } of vertices) {
        const screen = project(at);
        const distance = Math.hypot(screen.x - point.x, screen.y - point.y);
        if (distance <= spec.snap.radius && distance < best && !skip?.(shape, index)) [expected, best] = [at, distance];
      }
      times.scan.push(now() - start);
      start = now();
      const actual = snap(point, project, skip, spec.snap.radius);
      times.index.push(now() - start);
      expect(actual?.at ?? null).toBe(expected);
      if (!skip) expect(tree.find(point.x, point.y, spec.snap.radius)?.at ?? null).toBe(expected);
      if (expected) hits += 1;
    }
    expect(hits).toBeGreaterThan(spec.snap.queries / 4);
    report["snap query, linear scan"] = `${median(times.scan).toFixed(3)} ms`;
    report["snap query, index"] = `${median(times.index).toFixed(3)} ms`;
  });

  it("takes the first listed of equally near vertices", () => {
    const flat = ([x, y]: MapLonLat) => ({ x, y });
    const stacked = Array.from({ length: 500 }, () => ({ coordinates: [[1, 1]] as MapLonLat[] }));
    expect(createMapSnapIndex(stacked)({ x: 1, y: 1 }, flat)?.at).toBe(stacked[0].coordinates[0]);
    expect(createMapSnapIndex([{ coordinates: [[2, 1], [0, 1]] as MapLonLat[] }])({ x: 1, y: 1 }, flat)?.at).toEqual([2, 1]);
  });

  it("hovers, pans and changes hover and selection", async () => {
    const { canvas, frames, update } = await mount("select");
    const parses = descriptorParses("select");
    await frames("pointer move (select)", (frame) => hover(canvas, frame));
    await frames("camera frame", () => fireEvent.wheel(canvas, { deltaY: 1 }));
    await frames("hover lane change", (frame) => update({ hoverJson: `{"kind":"positions","id":"p-${frame}"}` }));
    await frames("selection lane change", (frame) => update({ selectionJson: `{"positions":["p-${frame}"]}` }));
    expect(parses.count).toBe(0);
  }, 600_000);

  it("draws with snapping", async () => {
    const { canvas, frames } = await mount("drawLine");
    fireEvent.keyDown(canvas, { key: " " });
    const parses = descriptorParses("drawLine");
    await frames("pointer move (draw with snap)", (frame) => hover(canvas, frame));
    expect(parses.count).toBe(0);
  }, 600_000);

  it("edits vertices of selected routes", async () => {
    const { canvas, frames, view } = await mount("editVertices", { selectionJson: JSON.stringify({ routes: Array.from({ length: spec.selectedRoutes }, (_, index) => `r-${index}`) }) });
    expect(view.container.querySelectorAll("[data-map-handle]").length).toBeGreaterThan(100);
    await frames("pointer move (vertex handles)", (frame) => hover(canvas, frame));
  }, 600_000);
});
