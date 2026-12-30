/** 🧪️ `TiledMapHost` production behaviour: tile credits, tile progress and recovery, feature dragging, feature keys and per-frame work. */
import overlay from "../../../../🧪️tests/overlay-layout.json";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { geoMercator } from "d3-geo";
import { animationFrameScheduler, auditTime, Subject } from "rxjs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { MapRenderer, type MapTileStatus } from "../../🖼️map-renderer/🟦️.ts";
import { readBoundedBody } from "../../🗃️tile-cache/🟦️.ts";
import attribution from "../🧫️fixtures/🧾️attribution/🔣️.json";
import tiles from "../🧫️fixtures/🚦️tile-status/🔣️.json";
import moves from "../🧫️fixtures/🚚️feature-move/🔣️.json";
import keys from "../🧫️fixtures/⌨️feature-keys/🔣️.json";
import lassoPath from "../🧫️fixtures/🪢️lasso-path/🔣️.json";
import type { MapWasmSession } from "../../../🪪️WasmSessionLoader/🟦️.tsx";

const { createMapSession } = vi.hoisted(() => ({ createMapSession: vi.fn() }));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (original) => ({
  ...(await original<typeof import("../../../🪪️WasmSessionLoader/🟦️.tsx")>()),
  createMapSession,
}));

const { camera } = moves;
const projection = geoMercator().center([camera.lon, camera.lat]).scale(camera.scale).translate([camera.width / 2, camera.height / 2]);

function sceneNode(patch: Partial<NonNullable<UiComponentSceneNode["tiledMap"]>> = {}): UiComponentSceneNode {
  return {
    type: "componentScene",
    controllerId: "controller",
    surfaceId: "surface",
    componentKind: "tiled-map",
    tiledMap: {
      mapDescriptorJson: JSON.stringify(moves.descriptor),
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
    cameraJson: vi.fn(() => '{"x":0,"y":0,"zoom":2}'),
    cameraLimitsJson: () => '{"min":0.05,"max":64}',
    fitWorldCamera: vi.fn(),
    pointerDownScreen: vi.fn(),
    pointerMoveScreen: vi.fn(),
    pointerUpScreen: vi.fn(),
    syncMapJson: vi.fn(),
    visibleVectorTilesJson: () => "[]",
    visibleVectorTilesRevision: () => 1,
    prefetchVectorTilesJson: () => "[]",
    visibleTilesJson: () => "[]",
    visibleTilesRevision: () => 1,
    prefetchTilesJson: () => "[]",
    setRenderMode: vi.fn(),
    setVectorStyle: vi.fn(),
    setLodMode: vi.fn(),
    setLayerVisibilityJson: vi.fn(),
    setLayerStrokeScaleJson: vi.fn(),
    syncInteraction: vi.fn(),
    setMapThemeJson: vi.fn(),
    rendererReady: () => true,
    hitTestFeatureJson: vi.fn((_x: number, _y: number) => "null"),
    featureScreenJson: vi.fn((_kind: string, _id: string) => '{"x":10,"y":20}'),
    lonLatAtScreenJson: vi.fn((x: number, y: number) => JSON.stringify(projection.invert!([x, y]))),
    free: vi.fn(),
  };
}

const disposals: (() => void)[] = [];

afterEach(() => {
  cleanup();
  disposals.splice(0).forEach((dispose) => dispose());
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.useRealTimers();
  createMapSession.mockReset();
});

async function mount(node: UiComponentSceneNode, locale: "en" | "de" = "en", session = stubSession()) {
  vi.useFakeTimers();
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(camera.width);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(camera.height);
  createMapSession.mockResolvedValue(session);
  const language = createShellI18nInstance(locale);
  disposals.push(() => disposeShellI18nInstance(language));
  const onAction = vi.fn();
  const element = (next: UiComponentSceneNode) => <UiI18nProvider instance={language}><TiledMapHost node={next} onAction={onAction} /></UiI18nProvider>;
  const view = render(element(node));
  const settle = async (ms = 100) => { await act(async () => { await vi.advanceTimersByTimeAsync(ms); }); };
  await settle();
  const sent = (action: string) => onAction.mock.calls.map(([call]) => call).filter((call) => call.action === action).map((call) => call.args);
  return { view, session, onAction, sent, settle, canvas: view.container.querySelector("canvas")!, update: (next: UiComponentSceneNode) => view.rerender(element(next)) };
}

describe("tile attribution", () => {
  it.each(attribution.cases)("credits the $renderMode sources in $locale with keyboard reachable links", async ({ renderMode, locale, links }) => {
    const { view } = await mount(sceneNode({ renderMode }), locale as "en" | "de");
    const anchors = [...view.container.querySelectorAll("a")];
    expect(anchors.map((anchor) => [anchor.textContent, anchor.getAttribute("href")])).toEqual(links);
    for (const anchor of anchors) {
      expect(anchor.hasAttribute(overlay.cell)).toBe(true);
      const frame = anchor.closest("[data-map-credits]");
      expect(frame?.hasAttribute(overlay.frame)).toBe(true);
      expect(frame?.classList.contains(`max-h-[${overlay.map.creditsHeight}]`)).toBe(true);
      expect(anchor.parentElement?.getAttribute("data-shared-border-scroll")).toBe(overlay.map.scrollAxis);
      expect(anchor.tabIndex).toBe(0);
      expect(anchor.rel).toContain("noopener");
    }
  });
});

describe("tile progress and failures", () => {
  function tileRenderer() {
    const uploaded = new Set<string>();
    const session = {
      attachCanvas: async () => undefined,
      setRenderMode: () => undefined,
      visibleTilesRevision: () => 1,
      visibleTilesJson: () => JSON.stringify(tiles.rows),
      prefetchTilesJson: () => "[]",
      hasTile: (z: number, x: number, y: number) => uploaded.has(`${z}/${x}/${y}`),
      uploadTile: (z: number, x: number, y: number) => uploaded.add(`${z}/${x}/${y}`),
      free: vi.fn(),
    } as unknown as MapWasmSession;
    const renderer = new MapRenderer("/osm/{z}/{x}/{y}.png", "/vt/{z}/{x}/{y}.pbf", session);
    const seen: MapTileStatus[] = [];
    renderer.onTileStatus = (status) => seen.push(status);
    disposals.push(() => renderer.dispose());
    return { renderer, seen, uploaded, attach: async () => { await renderer.attach({ width: 0, height: 0 } as HTMLCanvasElement, 256, 256, 1); renderer.setRenderMode("image"); } };
  }
  const statusOf = (url: string) => Object.entries(tiles.statuses).find(([key]) => url.endsWith(`/${key}.png`))![1];

  it("counts every visible tile once, a missing tile not being a failure", async () => {
    vi.useFakeTimers();
    vi.stubGlobal("fetch", vi.fn(async (url: string) => new Response(statusOf(url) === 200 ? new Uint8Array(4) : null, { status: statusOf(url) })));
    const { renderer, seen, attach } = tileRenderer();
    await attach();
    void renderer.refreshTiles();
    await vi.advanceTimersByTimeAsync(tiles.settleMs);
    expect(seen[0]).toEqual({ total: tiles.rows.length, done: 0, failed: 0 });
    expect(seen.at(-1)).toEqual(tiles.settled);
  });

  it("reports offline tiles as failed and loads them once the connection is back", async () => {
    vi.useFakeTimers();
    const fetchMock = vi.fn(async (): Promise<Response> => { throw new TypeError("offline"); });
    vi.stubGlobal("fetch", fetchMock);
    const { renderer, seen, uploaded, attach } = tileRenderer();
    await attach();
    void renderer.refreshTiles();
    await vi.advanceTimersByTimeAsync(tiles.settleMs);
    expect(seen.at(-1)).toEqual(tiles.offline);
    fetchMock.mockImplementation(async () => new Response(new Uint8Array(4)));
    renderer.recoverTiles();
    await vi.advanceTimersByTimeAsync(tiles.settleMs);
    expect(uploaded.size).toBe(tiles.rows.length);
    expect(seen.at(-1)).toEqual({ total: tiles.rows.length, done: tiles.rows.length, failed: 0 });
    const calls = fetchMock.mock.calls.length;
    renderer.recoverTiles();
    expect(fetchMock).toHaveBeenCalledTimes(calls);
  });

  it.each(tiles.body.cases)("admits a body of $chunks chunks only within the limit", async ({ chunks, bytes }) => {
    const body = () => new ReadableStream<Uint8Array>({ start(controller) { for (let index = 0; index < chunks; index++) controller.enqueue(new Uint8Array(tiles.body.chunk).fill(index)); controller.close(); } });
    const whole = await new Response(body()).arrayBuffer();
    const read = await readBoundedBody(new Response(body()), tiles.body.maxBytes);
    expect(read === null ? null : [...new Uint8Array(read)]).toEqual(bytes === null ? null : [...new Uint8Array(whole)]);
    expect(whole.byteLength > tiles.body.maxBytes).toBe(bytes === null);
  });

  it("shows progress, then the failure notice with a retry, and retries on the browser's online event", async () => {
    const session = stubSession();
    session.visibleVectorTilesJson = () => JSON.stringify(tiles.rows);
    const fetchMock = vi.fn(async (): Promise<Response> => { throw new TypeError("offline"); });
    vi.stubGlobal("fetch", fetchMock);
    const { view, settle } = await mount(sceneNode(), "en", Object.assign(session, { hasVectorTile: () => false, uploadVectorTile: vi.fn() }));
    const frame = view.getByRole("progressbar").closest("[data-map-tile-notice]");
    expect(frame?.hasAttribute(overlay.frame)).toBe(true);
    expect(frame?.firstElementChild?.getAttribute("data-shared-border-scroll")).toBe(overlay.map.scrollAxis);
    expect(view.getByRole("progressbar").getAttribute("aria-valuemax")).toBe(String(tiles.rows.length));
    await settle(tiles.settleMs);
    expect(view.container.querySelector('[role="progressbar"]')).toBeNull();
    const notice = `Map tiles not loaded: ${tiles.rows.length}`;
    expect(view.container.textContent).toContain(notice);
    fetchMock.mockImplementation(async () => new Response(new Uint8Array(4)));
    await act(async () => { window.dispatchEvent(new Event("online")); await vi.advanceTimersByTimeAsync(100); });
    expect(view.container.textContent).not.toContain(notice);
  });
});

describe("dragging a selected feature", () => {
  const selected = (collection: string, id: string) => sceneNode({ selectionJson: JSON.stringify({ [collection]: [id] }) });
  const expected = ({ from, to, anchor }: (typeof moves.drags)[number]) => {
    const [a, b] = [projection.invert!(from as [number, number])!, projection.invert!(to as [number, number])!];
    return { lon: anchor[0] + b[0] - a[0], lat: anchor[1] + b[1] - a[1] };
  };
  const pointer = (point: number[], extra = {}) => ({ pointerId: 1, pointerType: "mouse", button: 0, clientX: point[0], clientY: point[1], ...extra });

  it.each(moves.drags)("moves the $kind by its pointer travel with a preview", async (drag) => {
    const { canvas, view, session, sent } = await mount(selected(drag.collection, drag.featureId));
    session.hitTestFeatureJson.mockReturnValue(JSON.stringify({ kind: drag.kind, id: drag.featureId }));
    fireEvent.pointerDown(canvas, pointer(drag.from));
    fireEvent.pointerMove(window, pointer(drag.to));
    expect(view.container.querySelector("[data-map-move-preview] g")?.getAttribute("transform")).toBe(`translate(${drag.to[0] - drag.from[0]} ${drag.to[1] - drag.from[1]})`);
    fireEvent.pointerUp(window, pointer(drag.to));
    expect(sent("moveFeature")).toEqual([{ surfaceId: "surface", collection: drag.collection, featureId: drag.featureId, ...expected(drag) }]);
    expect(sent("interactionSelect")).toEqual([]);
    expect(view.container.querySelector("[data-map-move-preview]")).toBeNull();
  });

  it("cancels the move on Escape", async () => {
    const [drag] = moves.drags;
    const { canvas, view, session, onAction } = await mount(selected(drag.collection, drag.featureId));
    session.hitTestFeatureJson.mockReturnValue(JSON.stringify({ kind: drag.kind, id: drag.featureId }));
    fireEvent.pointerDown(canvas, pointer(drag.from));
    fireEvent.pointerMove(window, pointer(drag.to));
    onAction.mockClear();
    fireEvent.keyDown(canvas, { key: "Escape" });
    fireEvent.pointerUp(window, pointer(drag.to));
    expect(view.container.querySelector("[data-map-move-preview]")).toBeNull();
    expect(onAction).not.toHaveBeenCalled();
  });

  it("leaves a click on a selected feature and a drag on an unselected one to selection", async () => {
    const [drag] = moves.drags;
    const { canvas, session, sent } = await mount(selected("routes", "route-1"));
    session.hitTestFeatureJson.mockReturnValue(JSON.stringify({ kind: drag.kind, id: drag.featureId }));
    Object.assign(session, { featuresInRectJson: () => "{}" });
    fireEvent.pointerDown(canvas, pointer(drag.from));
    fireEvent.pointerMove(window, pointer(drag.to));
    fireEvent.pointerUp(window, pointer(drag.to));
    expect(sent("moveFeature")).toEqual([]);
    expect(sent("clearSelection")).toHaveLength(1);
  });
});

describe("feature keys", () => {
  const descriptor = JSON.stringify({
    overlays: { positions: keys.features.map(([, id, label], index) => ({ id, label, coordinates: [[8 + index, 47]] })) },
    policy: { overlays: [{ id: "positions", geometry: "point", granularity: "position" }] },
  });
  const node = (ids: (string | null)[]) => sceneNode({ mapDescriptorJson: descriptor, selectionJson: JSON.stringify({ positions: ids.filter(Boolean) }) });

  it("steps, focuses and clears the selection from the keyboard", async () => {
    const { canvas, sent, onAction, update } = await mount(node([]));
    for (const step of keys.steps) {
      onAction.mockClear();
      expect(fireEvent.keyDown(canvas, { key: step.key })).toBe(false);
      if (step.focuses) expect(sent("focusFeature")).toEqual([{ surfaceId: "surface", featureId: step.focuses, featureKind: "position" }]);
      else if (step.selects === null) expect(sent("clearSelection")).toHaveLength(1);
      else expect(JSON.parse(sent("interactionSelect")[0]!.targets as string)).toEqual([{ granularity: "feature", id: step.selects }]);
      if (step.selects !== undefined) update(node([step.selects]));
    }
  });

  it("lets unhandled keys bubble", async () => {
    const { canvas, onAction } = await mount(node([]));
    onAction.mockClear();
    for (const key of keys.bubbles) expect(fireEvent.keyDown(canvas, { key }), key).toBe(true);
    expect(onAction).not.toHaveBeenCalled();
  });

  it.each(["en", "de"] as const)("names the map and announces the selection in %s", async (locale) => {
    const text = keys.announcements[locale];
    const { canvas, view, update } = await mount(node([]), locale);
    expect(view.getByRole("application", { name: text.name })).toBe(canvas);
    expect(document.getElementById(canvas.getAttribute("aria-describedby")!)?.textContent).toContain("N ");
    const live = () => view.container.querySelector("[data-map-announcement]")!.textContent;
    expect(live()).toBe("");
    update(node(["position-2"]));
    expect(live()).toBe(text.one);
    update(node(["position-1", "position-2"]));
    expect(live()).toBe(text.many);
    update(node([]));
    expect(live()).toBe(text.cleared);
  });

  it.each(["en", "de"] as const)("announces an unnamed feature by position, never by id, in %s", async (locale) => {
    const unnamed = sceneNode({ mapDescriptorJson: JSON.stringify({ overlays: { positions: keys.features.map(([, id], index) => ({ id, coordinates: [[8 + index, 47]] })) }, policy: { overlays: [{ id: "positions", geometry: "point", granularity: "position" }] } }), selectionJson: JSON.stringify({ positions: ["position-2"] }) });
    const { view } = await mount(unnamed, locale);
    expect(view.container.querySelector("[data-map-announcement]")!.textContent).toBe(keys.announcements[locale].unnamed);
  });
});

describe("per frame work", () => {
  it("hit tests hover once per animation frame, at the latest pointer position", async () => {
    const { canvas, session, settle } = await mount(sceneNode());
    const reference = vi.fn();
    const points = new Subject<number>();
    const subscription = points.pipe(auditTime(0, animationFrameScheduler)).subscribe(reference);
    session.hitTestFeatureJson.mockClear();
    for (let x = 1; x <= 5; x++) {
      fireEvent.pointerMove(canvas, { pointerId: 1, pointerType: "mouse", clientX: x, clientY: 7 });
      points.next(x);
    }
    expect(session.hitTestFeatureJson).not.toHaveBeenCalled();
    await settle(20);
    subscription.unsubscribe();
    expect(reference).toHaveBeenCalledExactlyOnceWith(5);
    expect(session.hitTestFeatureJson).toHaveBeenCalledExactlyOnceWith(5, 7);
  });

  it("keeps a feature label in a shared frame only while the map can locate it", async () => {
    const { canvas, session, settle, view } = await mount(sceneNode({ hoverJson: '{"kind":"position","id":"position-1"}' }));
    Object.assign(session, { wheelScreen: vi.fn() });
    const pane = view.container.querySelector<HTMLElement>("[data-pane-overlay]");
    expect(pane?.querySelector("[data-shared-border-frame]")).toBeTruthy();
    expect(pane!.style.getPropertyValue("--pane-anchor-x")).toBe("10px");
    expect(pane!.style.getPropertyValue("--pane-anchor-y")).toBe("20px");
    for (const [index, point] of ["null", '{"x":-1,"y":12}', '{"x":3,"y":7}'].entries()) {
      session.featureScreenJson.mockReturnValue(point);
      session.cameraJson.mockReturnValue(JSON.stringify({ x: index + 1, y: 0, zoom: 2 }));
      fireEvent.wheel(canvas, { deltaY: -120 });
      await settle(200);
      expect(pane!.style.visibility).toBe(index === 2 ? "visible" : "hidden");
    }
    expect(pane!.style.getPropertyValue("--pane-anchor-x")).toBe("3px");
  });

  it("places the popup only when a painted frame changed the camera, without polling in between", async () => {
    const { canvas, session, settle } = await mount(sceneNode({ hoverJson: '{"kind":"position","id":"position-1"}' }));
    Object.assign(session, { wheelScreen: vi.fn() });
    await settle(100);
    session.featureScreenJson.mockClear();
    session.cameraJson.mockClear();
    await settle(200);
    expect(session.cameraJson).not.toHaveBeenCalled();
    expect(session.featureScreenJson).not.toHaveBeenCalled();
    session.cameraJson.mockReturnValue('{"x":1,"y":0,"zoom":2}');
    fireEvent.wheel(canvas, { deltaY: -120 });
    await settle(200);
    expect(session.featureScreenJson).toHaveBeenCalledOnce();
  });

  it("repaints a growing lasso once per animation frame and queries the whole path on release", async () => {
    const featuresInPolygonJson = vi.fn((_points: string, _crossing: boolean) => "{}");
    const { canvas, view, settle } = await mount(sceneNode({ selectionMethod: "lasso" }), "en", Object.assign(stubSession(), { featuresInPolygonJson }));
    const pointer = ([clientX, clientY]: number[]) => ({ pointerId: 1, pointerType: "mouse", button: 0, clientX, clientY });
    const drawn = () => view.container.querySelector("polygon")?.getAttribute("points") ?? null;
    const reference = vi.fn();
    const moves = new Subject<string>();
    const path = [lassoPath.start];
    const subscription = moves.pipe(auditTime(0, animationFrameScheduler)).subscribe(reference);
    fireEvent.pointerDown(canvas, pointer(lassoPath.start));
    let painted: string | null = null;
    for (const frame of lassoPath.frames) {
      for (const point of frame) {
        fireEvent.pointerMove(window, pointer(point));
        path.push(point);
        moves.next(path.map((row) => row.join(",")).join(" "));
      }
      expect(drawn()).toBe(painted);
      await settle(20);
      painted = reference.mock.lastCall![0] as string;
      expect(drawn()).toBe(painted);
    }
    expect(reference).toHaveBeenCalledTimes(lassoPath.frames.length);
    subscription.unsubscribe();
    fireEvent.pointerMove(window, pointer(lassoPath.release));
    fireEvent.pointerUp(window, pointer(lassoPath.release));
    await settle(20);
    expect(drawn()).toBeNull();
    expect(JSON.parse(featuresInPolygonJson.mock.calls[0][0])).toEqual([...path, lassoPath.release, lassoPath.release]);
  });
});
