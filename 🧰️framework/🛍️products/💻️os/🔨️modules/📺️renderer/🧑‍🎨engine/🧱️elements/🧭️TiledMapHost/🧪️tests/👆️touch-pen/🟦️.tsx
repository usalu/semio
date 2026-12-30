/** 👆️ `TiledMapHost` finger and pen editing: double tap, closing, vertex delete and draft buttons, pinch during a draft, hit targets, forced colors and motion, with the classes compiled by Tailwind. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import { geoMercator } from "d3-geo";
import { compile } from "tailwindcss";
import { compile as compileTheme } from "@tailwindcss/node";
import { dirname, resolve } from "node:path";
import { readFileSync } from "node:fs";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TiledMapHost } from "../../🟦️.tsx";
import { MAP_CHIP_CONTRAST_CLASS, MAP_LINE_CONTRAST_CLASS } from "../../🫵️map-input/🟦️.ts";
import type { MapLonLat } from "../../📐️map-parsing/🟦️.ts";
import overlay from "../../../../🧪️tests/overlay-layout.json";
import fixture from "../🧫️fixtures/🖊️editing/🔣️.json";
import touch from "../🧫️fixtures/👆️touch-pen/🔣️.json";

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

const tap = (mounted: Awaited<ReturnType<typeof mount>>, point: number[], pointerType: string, pointerId = 1) => mounted.click(point, { pointerType, pointerId });
const button = (mounted: Awaited<ReturnType<typeof mount>>, id: string) => mounted.view.container.querySelector<HTMLButtonElement>(`[data-map-action="${id}"]`);
const vertices = (mounted: Awaited<ReturnType<typeof mount>>) => mounted.view.container.querySelectorAll("[data-map-draft-vertex]").length;

describe("finger and pen drawing", () => {
  it.each(touch.doubleTap)("finishes a $tool with a $pointerType double tap within its tolerance", async ({ tool, pointerType, taps, vertices: count }) => {
    const mounted = await mount(sceneNode(tool));
    taps.forEach((point) => tap(mounted, point, pointerType));
    expect(mounted.drawn()[0]?.coordinates.length ?? 0).toBe(count);
  });

  it.each(touch.close)("closes a polygon from a $pointerType tap near the first vertex: $closes", async ({ pointerType, taps, closes }) => {
    const mounted = await mount(sceneNode("drawPolygon"));
    taps.forEach((point) => tap(mounted, point, pointerType));
    expect(mounted.drawn()).toHaveLength(closes ? 1 : 0);
  });

  it.each(["en", "de"] as const)("offers finish, undo and cancel buttons in %s", async (locale) => {
    const mounted = await mount(sceneNode("drawLine"), locale);
    expect(mounted.view.container.querySelector("[data-map-actions]")).toBeNull();
    tap(mounted, [100, 100], "touch");
    expect(button(mounted, "finishDraft")!.disabled).toBe(true);
    tap(mounted, [200, 100], "touch");
    tap(mounted, [200, 200], "touch");
    expect(mounted.view.getByRole("button", { name: locale === "de" ? "Abschließen" : "Finish" })).toBe(button(mounted, "finishDraft"));
    fireEvent.click(button(mounted, "undoVertex")!);
    expect(vertices(mounted)).toBe(2);
    fireEvent.click(button(mounted, "finishDraft")!);
    expect(mounted.drawn()[0].coordinates).toHaveLength(2);
    tap(mounted, [100, 100], "touch");
    fireEvent.click(button(mounted, "cancelDraft")!);
    expect(vertices(mounted)).toBe(0);
    expect(mounted.view.container.querySelector("[data-map-actions]")).toBeNull();
  });

  it("measures with taps and clears by button without writing the document", async () => {
    const mounted = await mount(sceneNode("measure"));
    tap(mounted, [100, 100], "pen");
    tap(mounted, [200, 100], "pen");
    const group = mounted.view.container.querySelector("[data-map-overlays]")!;
    expect(group.hasAttribute(overlay.frame)).toBe(true);
    expect(group.classList.contains(`max-h-[${overlay.map.overlayHeight}]`)).toBe(true);
    expect(group.firstElementChild?.getAttribute("data-shared-border-scroll")).toBe(overlay.map.scrollAxis);
    expect(group.querySelector("[data-map-measure]")).toBeTruthy();
    const legend = group.querySelector("details")!;
    expect(legend.open).toBe(overlay.map.legendExpanded);
    fireEvent.click(legend.querySelector("summary")!);
    expect(legend.open).toBe(false);
    expect(group.querySelector("[data-map-measure]")).toBeTruthy();
    const bar = mounted.view.container.querySelector("[data-map-actions]")!;
    expect(bar.hasAttribute(overlay.frame)).toBe(true);
    expect(bar.firstElementChild?.getAttribute("data-shared-border-scroll")).toBe(overlay.map.scrollAxis);
    expect(bar.firstElementChild?.hasAttribute("data-shared-border-wrap")).toBe(true);
    for (const id of overlay.map.actions) expect(bar.querySelector(`[data-map-action="${id}"]`)?.hasAttribute(overlay.cell)).toBe(true);
    fireEvent.click(button(mounted, "finishDraft")!);
    expect(button(mounted, "finishDraft")).toBeNull();
    fireEvent.click(button(mounted, "cancelDraft")!);
    expect(mounted.view.container.querySelector("[data-map-measure]")).toBeNull();
    expect(mounted.drawn()).toEqual([]);
  });

  it("keeps the draft through a pinch and places no vertex for either finger", async () => {
    const mounted = await mount(sceneNode("drawLine"));
    tap(mounted, [100, 100], "touch");
    const finger = (point: number[], pointerId: number) => mounted.pointer(point, { pointerType: "touch", pointerId });
    fireEvent.pointerDown(mounted.canvas, finger([150, 150], 2));
    fireEvent.pointerDown(mounted.canvas, finger([250, 150], 3));
    fireEvent.pointerMove(window, finger([300, 150], 3));
    fireEvent.pointerUp(window, finger([300, 150], 3));
    fireEvent.pointerUp(window, finger([150, 150], 2));
    expect(vertices(mounted)).toBe(1);
    expect(mounted.drawn()).toEqual([]);
  });

  it("ignores pen hover and places one vertex for a pressing pen that jitters", async () => {
    const mounted = await mount(sceneNode("drawLine"));
    fireEvent.pointerMove(mounted.canvas, mounted.pointer([60, 60], { pointerType: "pen", buttons: 0, pressure: 0 }));
    expect(vertices(mounted)).toBe(0);
    fireEvent.pointerDown(mounted.canvas, mounted.pointer([100, 100], { pointerType: "pen", pressure: 0.4 }));
    fireEvent.pointerMove(window, mounted.pointer([103, 102], { pointerType: "pen", pressure: 0.9 }));
    fireEvent.pointerUp(window, mounted.pointer([103, 102], { pointerType: "pen", pressure: 0 }));
    expect(vertices(mounted)).toBe(1);
    expect(mounted.session.pointerDownScreen).not.toHaveBeenCalled();
  });
});

describe("finger and pen vertex editing", () => {
  const route = overlays.routes[0].coordinates;
  const node = () => sceneNode("editVertices", { selectionJson: JSON.stringify({ routes: ["route-1"] }) });
  const press = (mounted: Awaited<ReturnType<typeof mount>>, kind: string, index: number, point: number[], extra = {}) => fireEvent.pointerDown(mounted.handle(kind, index), mounted.pointer(point, { pointerType: "touch", ...extra }));
  const release = (mounted: Awaited<ReturnType<typeof mount>>, point: number[], extra = {}) => fireEvent.pointerUp(window, mounted.pointer(point, { pointerType: "touch", ...extra }));

  it("deletes a tapped vertex by button", async () => {
    const mounted = await mount(node());
    expect(button(mounted, "deleteVertex")).toBeNull();
    const at = screenOf(route[1]);
    press(mounted, "vertex", 1, [at.x, at.y]);
    release(mounted, [at.x, at.y]);
    expect(mounted.sent("editVertex")).toEqual([]);
    fireEvent.click(button(mounted, "deleteVertex")!);
    expect(mounted.sent("editVertex")[0]).toMatchObject({ operation: "delete", index: 1 });
    expect(button(mounted, "deleteVertex")!.disabled).toBe(true);
  });

  it("drags a vertex, inserts a tapped midpoint despite finger jitter and drops the drag for a second finger", async () => {
    const mounted = await mount(node());
    press(mounted, "midpoint", 1, [0, 0]);
    fireEvent.pointerMove(window, mounted.pointer([4, 3], { pointerType: "touch" }));
    release(mounted, [4, 3]);
    expect(mounted.sent("editVertex")[0]).toMatchObject({ operation: "insert", index: 1 });
    press(mounted, "vertex", 0, [0, 0]);
    fireEvent.pointerMove(window, mounted.pointer([60, 60], { pointerType: "touch" }));
    fireEvent.pointerDown(mounted.canvas, mounted.pointer([200, 200], { pointerType: "touch", pointerId: 2 }));
    release(mounted, [60, 60]);
    release(mounted, [200, 200], { pointerId: 2 });
    expect(mounted.sent("editVertex")).toHaveLength(1);
    press(mounted, "vertex", 0, [0, 0]);
    fireEvent.pointerMove(window, mounted.pointer([70, 70], { pointerType: "touch" }));
    release(mounted, [70, 70]);
    expect(mounted.sent("editVertex")[1]).toMatchObject({ operation: "move", index: 0 });
  });

  it.each(["touch", "pen"])("grows handles and buttons to 44 px after a %s press", async (pointerType) => {
    const mounted = await mount(node());
    expect(mounted.handle("vertex", 0).hasAttribute("data-map-coarse")).toBe(false);
    fireEvent.pointerDown(mounted.handle("vertex", 0), mounted.pointer([0, 0], { pointerType }));
    release(mounted, [0, 0], { pointerType });
    for (const kind of ["vertex", "midpoint"]) expect(mounted.handle(kind, 1).className.split(" ")).toContain("size-[44px]");
    expect(mounted.view.container.querySelector("[data-map-actions]")!.className).toContain("[&_button]:min-h-[44px]");
  });
});

describe("contrast and motion", () => {
  it("compiles every contrast and touch class to CSS", async () => {
    const mounted = await mount(sceneNode("editVertices", { selectionJson: JSON.stringify({ routes: ["route-1"] }) }));
    const used = [...mounted.view.container.querySelectorAll("*")].flatMap((element) => (element.getAttribute("class") ?? "").split(/\s+/));
    const wanted = [...new Set([...used, ...MAP_LINE_CONTRAST_CLASS.split(" "), ...MAP_CHIP_CONTRAST_CLASS.split(" ")].filter((name) => /forced-colors|contrast|pointer:coarse|44px/.test(name)))];
    expect(wanted.length).toBeGreaterThan(10);
    const compiler = await compile("@theme { --color-foreground: black; --color-ring: black; --spacing: 0.25rem; } @tailwind utilities;");
    let css = compiler.build([]);
    for (const name of wanted) {
      const next = compiler.build([name]);
      expect(next.length, name).toBeGreaterThan(css.length);
      css = next;
    }
    for (const query of ["(forced-colors: active)", "(prefers-contrast: more)", "(pointer:coarse)", "[data-contrast=more]"]) expect(css).toContain(query);
  });

  it("marks legend, readout, handles, draft lines and notices for forced colors", async () => {
    const mounted = await mount(sceneNode("drawLine"));
    tap(mounted, [100, 100], "mouse");
    const of = (selector: string) => mounted.view.container.querySelector(selector)!.getAttribute("class")!;
    expect(of("[data-map-editing-preview]")).toContain("forced-colors:stroke-[Highlight]");
    expect(of("[data-map-legend] span")).toContain("forced-colors:[forced-color-adjust:none]");
    for (const chip of mounted.view.container.querySelectorAll("[data-glass-chip]")) expect(chip.className).toContain("forced-colors:border");
  });

  it("animates nothing, so reduced motion needs no alternative", async () => {
    const mounted = await mount(sceneNode("drawLine"));
    tap(mounted, [100, 100], "touch");
    for (const element of mounted.view.container.querySelectorAll("*")) expect(element.getAttribute("class") ?? "").not.toMatch(/(^|\s|:)(animate|transition|duration)(-|\s|$)/);
  });
});

it("keeps every touch action reachable between the map controls and credits", async () => {
  const path = resolve(import.meta.dirname, "../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css");
  const theme = await compileTheme(readFileSync(path, "utf8"), { base: dirname(path), from: path, onDependency: () => {} });
  const browser = await launchChromium();
  try {
    for (const locale of overlay.locales) {
      const mounted = await mount(sceneNode("measure"), locale as "en" | "de");
      tap(mounted, [100, 100], "touch");
      tap(mounted, [200, 100], "touch");
      vi.useRealTimers();
      const root = mounted.view.container;
      const css = theme.build([...new Set(Array.from(root.querySelectorAll("[class]")).flatMap(el => [...el.classList]))]);
      const page = await browser.newPage({ hasTouch: true });
      await page.setContent(`<div class="semio-scope">${root.innerHTML}</div>`);
      await page.addStyleTag({ content: css });
      for (const size of overlay.sizes) {
        await page.setViewportSize(size);
        const metrics = await page.evaluate(() => {
          const actions = document.querySelector<HTMLElement>("[data-map-actions]")!;
          const scroll = actions.querySelector<HTMLElement>("[data-shared-border-scroll]")!;
          const before = actions.getBoundingClientRect();
          const credits = document.querySelector("[data-map-credits]")!.getBoundingClientRect();
          const buttons = Array.from(actions.querySelectorAll("button"));
          const navigation = document.querySelector("[data-map-controls] [data-shared-border-scroll]")!.getBoundingClientRect();
          const search = document.querySelector("[data-map-place-finder]")!.getBoundingClientRect();
          const reachable = buttons.every(button => {
            button.scrollIntoView({ block: "nearest" });
            const rect = button.getBoundingClientRect();
            return rect.top >= before.top - 1 && rect.bottom <= before.bottom + 1 && rect.left >= innerWidth / 2 - 1 && rect.right <= innerWidth + 1;
          });
          const boxes = Array.from(document.querySelectorAll("[data-map-column=end] > *, [data-map-dock] > *, [data-map-action]"), element => {
            const { x, y, width, height } = element.getBoundingClientRect();
            return [x, y, width, height];
          });
          return { boxes, creditHeight: credits.height, controls: navigation.height, joined: search.top >= 0 && search.bottom <= navigation.top + 1 && navigation.bottom <= before.top + 1, count: buttons.length, reachable, fixed: before.top === actions.getBoundingClientRect().top, bounded: before.top >= 0 && before.bottom <= credits.top + 1 && credits.bottom <= innerHeight + 1 && scroll.scrollWidth <= scroll.clientWidth, height: before.height };
        });
        expect(metrics, JSON.stringify({ locale, size, metrics })).toMatchObject({ count: overlay.map.actions.length, joined: true, fixed: true, reachable: true, bounded: true });
        expect(metrics.height).toBeGreaterThanOrEqual(overlay.map.touchMinimum);
        expect(metrics.controls).toBeGreaterThanOrEqual(overlay.map.touchMinimum);
        expect(metrics.creditHeight).toBeGreaterThan(0);
      }
      fireEvent.change(root.querySelector('[role="combobox"]')!, { target: { value: overlay.map.search } });
      const expandedCss = theme.build([...new Set(Array.from(root.querySelectorAll("[class]")).flatMap(el => [...el.classList]))]);
      await page.setContent(`<div class="semio-scope">${root.innerHTML}</div>`);
      await page.addStyleTag({ content: expandedCss });
      await page.setViewportSize(overlay.sizes[0]!);
      const expanded = await page.evaluate(() => {
        const height = (selector: string) => document.querySelector(selector)?.getBoundingClientRect().height ?? 0;
        const frame = document.querySelector("[data-map-place-finder]")!;
        return { list: height('[role="listbox"]'), credits: height("[data-map-credits]"), scroll: frame.firstElementChild?.getAttribute("data-shared-border-scroll") };
      });
      expect(expanded, JSON.stringify(expanded)).toMatchObject({ scroll: overlay.map.scrollAxis });
      expect(expanded.list).toBeGreaterThanOrEqual(overlay.map.touchMinimum);
      expect(expanded.credits).toBeGreaterThan(0);
      await page.close();
      mounted.view.unmount();
    }
  } finally { await browser.close(); }
}, 90000);
