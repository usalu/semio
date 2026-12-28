// @vitest-environment jsdom

import Ajv2020 from "ajv/dist/2020.js";
import { useContext } from "react";
import { InterpretedUiNode } from "../../../🗣️Interpreter/🟦️.tsx";
import { registerComponentSceneHostV1 } from "../../../🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import type { ComponentSceneHostProps } from "@semio-tech/framework";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { uiI18n } from "@semio-tech/ui-react";
import { Matrix3, Vector3 } from "three";
import { afterEach, expect, it, vi } from "vitest";
import { beginActiveInput, readActiveInput, WindowActiveUtilityContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { Paint2dHost } from "../../🟦️.tsx";
import { HELD_PRESS_RESYNC_MS } from "../../🚦️held-press/🟦️.ts";
import { TransientNoticePortContext } from "../../../🏛️ShellHost/🍞️transient-notice/📣️port/🟦️.ts";
import { createToolRegistersV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1 } from "../../../🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import { windowInputReadersV1 } from "../../../🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { invokeProgramInputV1, withDeclaredCommandAddressV1 } from "../../../🏛️ShellHost/📨️program-invocation/🟦️.ts";
import type { ShellInputActionV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import type { RasterWasmSession } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import rasterBackingStore from "../🧫️fixtures/raster-backing-store.json";
import fixture from "../🧫️fixtures/🧭️navigator-camera/🔣️.json";
import layerPicker from "../🧫️fixtures/default-layer-picker.json";
import toolTransitions from "../🧫️fixtures/tool-transition.json";
import viewportFixture from "../../../../🧪️tests/🧫️fixtures/paint2d-viewport.json";

const createRasterSession = vi.hoisted(() => vi.fn(() => new Promise<RasterWasmSession>(() => {})));
vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (load) => ({ ...await load<Record<string, unknown>>(), createRasterSession }));

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); createRasterSession.mockReset(); });

it("the Navigator wheel changes its own camera and primary clicking addresses the linked Composite", async () => {
  await uiI18n.changeLanguage("en");
  for (const sample of fixture.cases) {
    const actions: any[] = [];
    const scene = { documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson: JSON.stringify(sample.camera), selectionJson: "[]", activeUtility: "brush", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1,paintTarget:"pixels" as const,maskValue:255,fillTolerance:24,editingOptions:{filterKind:"brightness" as const,filterAmount:0,imageGrid:{x:0,y:0,width:512,height:512,bilinear:true}}, viewMode: "navigator" as const, compositeCameraJson: JSON.stringify({ x: 8, y: 9, zoom: 3 }), compositeWindowId: fixture.linkedCompositeId, ...(sample.viewport ? { compositeViewportJson: JSON.stringify(sample.viewport) } : {}) };
    const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "navigator-camera", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={action => { actions.push(action); }} />);
    const host = view.container.querySelector<HTMLElement>('[data-surface-id="navigator-camera"]')!;
    const [x, y, width, height] = sample.surface;
    vi.spyOn(host, "getBoundingClientRect").mockReturnValue({ x, y, width, height, left: x, top: y, right: x + width, bottom: y + height, toJSON: () => ({}) });
    await act(async () => { host.querySelector(".z-30")!.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, clientX: sample.point[0], clientY: sample.point[1], deltaY: sample.deltaY })); });
    expect(actions, sample.id).toHaveLength(1);
    expect(actions[0].action).toBe("setCamera");
    expect(actions[0].controllerId).toBe("raster");
    expect(actions[0].args.surfaceId).toBe("navigator-camera");
    expect(actions[0].args.targetWindowId).toBeUndefined();
    for (const key of ["x", "y", "zoom"] as const) expect(actions[0].args.camera[key], sample.id).toBeCloseTo(sample.expected[key], 10);
    view.rerender(<Paint2dHost key={sample.id} node={{ type: "componentScene", surfaceId: "navigator-camera", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={action => { actions.push(action); }} />);
    const recenterHost = view.container.querySelector<HTMLElement>('[data-surface-id="navigator-camera"]')!;
    vi.spyOn(recenterHost, "getBoundingClientRect").mockReturnValue(new DOMRect(x, y, width, height));
    const input = recenterHost.querySelector<HTMLElement>(".z-30")!;
    input.setPointerCapture = () => {};
    input.hasPointerCapture = () => false;
    await act(async () => {
      for (const phase of ["pointerdown", "pointermove"]) input.dispatchEvent(new PointerEvent(phase, { bubbles: true, pointerId: 1, button: 0, clientX: sample.point[0] - 5, clientY: sample.point[1] + 5 }));
    });
    expect(actions, sample.id).toHaveLength(1);
    view.rerender(<Paint2dHost key={sample.id} node={{ type: "componentScene", surfaceId: "navigator-camera", controllerId: "raster", componentKind: "paint2d", paint2d: { ...scene, compositeWindowId: fixture.relinkedCompositeId } }} onAction={action => { actions.push(action); }} />);
    await act(async () => {
      input.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, pointerId: 1, button: 0, clientX: sample.point[0], clientY: sample.point[1] }));
    });
    expect(actions[1]).toEqual({
      controllerId: "raster", action: "recenterComposite",
      args: { surfaceId: "navigator-camera", targetWindowId: fixture.linkedCompositeId, ...sample.recenter },
    });
    const commandId = "recenterComposite";
    const target = { pluginId: "raster", app: { id: "editor", commands: [{ id: commandId }] } };
    const command = withDeclaredCommandAddressV1(actions[1] as ShellInputActionV1, target);
    const origin = { windowId: "navigator-camera", focusedWindowId: fixture.relinkedCompositeId };
    const authority = { sequence: 1 };
    const handleAction = vi.fn(async () => {});
    const handleCommand = vi.fn(async (_instance: number, invocation: string, _view: typeof origin, _dispatch: typeof authority) => JSON.parse(invocation));
    const received = await invokeProgramInputV1({ handleAction, handleCommand }, 1, command, () => "", origin, authority);
    expect(handleAction).not.toHaveBeenCalled();
    expect(handleCommand).toHaveBeenCalledExactlyOnceWith(1, expect.any(String), origin, authority);
    expect(received).toEqual({
      address: { owner: { app: { pluginId: "raster", appId: "editor" } }, commandId },
      arguments: { surfaceId: "navigator-camera", targetWindowId: fixture.linkedCompositeId, ...sample.recenter },
    });
    expect(input).toBe(view.getByRole("application", { name: "Raster navigator" }));
    await act(async () => input.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, key: "ArrowRight" })));
    expect(actions[2]).toEqual({
      controllerId: "raster", action: "setCamera",
      args: { surfaceId: "navigator-camera", camera: { ...sample.camera, x: sample.camera.x + 40 / sample.camera.zoom } },
    });
    await act(async () => input.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, key: "Enter" })));
    expect(actions[3]).toEqual({
      controllerId: "raster", action: "recenterComposite",
      args: { surfaceId: "navigator-camera", targetWindowId: fixture.relinkedCompositeId, x: sample.camera.x + 40 / sample.camera.zoom, y: sample.camera.y },
    });
    cleanup();
  }
});

it("the resulting camera preserves the wheel anchor through Three matrix inversion", () => {
  for (const sample of fixture.cases) {
    const viewport = { width: sample.surface[2], height: sample.surface[3] };
    const screen = new Vector3(sample.point[0] - sample.surface[0], sample.point[1] - sample.surface[1], 1);
    const unproject = (camera: typeof sample.camera) => screen.clone().applyMatrix3(new Matrix3().set(camera.zoom, 0, viewport.width / 2 - camera.x * camera.zoom, 0, camera.zoom, viewport.height / 2 - camera.y * camera.zoom, 0, 0, 1).invert());
    expect(unproject(sample.camera).distanceTo(unproject(sample.expected)), sample.id).toBeLessThan(1e-9);
  }
});

it("keeps the raster backing store intact on identical observations and retired callbacks", async () => {
  await uiI18n.changeLanguage("en");
  let size = rasterBackingStore.initial;
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, 0, size.width, size.height));
  vi.stubGlobal("devicePixelRatio", size.dpr);
  const observers: { notify: () => void; active: boolean }[] = [];
  vi.stubGlobal("ResizeObserver", class {
    private readonly owner: typeof observers[number];

    constructor(notify: () => void) { this.owner = { notify, active: false }; }
    observe() { this.owner.active = true; observers.push(this.owner); }
    disconnect() { this.owner.active = false; }
  });
  const width = vi.spyOn(HTMLCanvasElement.prototype, "width", "set");
  const height = vi.spyOn(HTMLCanvasElement.prototype, "height", "set");
  const cameraJson = '{"x":0,"y":0,"zoom":1}';
  const attached = Promise.withResolvers<void>();
  const noop = () => {};
  const session: RasterWasmSession = {
    gpuReady: () => true, attachCanvas: vi.fn(() => attached.promise), setSize: vi.fn(),
    renderFrame: () => false, renderProgressJson: () => '{"pending":false,"completed":0,"total":0,"error":null}',
    cancelRender: noop, setCamera: noop, wheelScreen: noop, pointerDownScreen: noop, pointerMoveScreen: noop,
    pointerUpScreen: noop, pointerCancelScreen: noop, syncDocumentJson: noop, uploadLayerImage: noop,
    uploadRasterImageKey: noop, shareRasterImageKey: () => false, releaseRasterImageKey: noop, holdsRasterImageKey: () => true, setActiveUtility: noop, setBrushSize: noop, setBrushOpacity: noop,
    syncInteraction: noop, setCanvasThemeJson: noop, cameraJson: () => cameraJson, setViewMode: noop,
    pickTargetsAtScreenJson: () => "[]", marqueeHitsJson: () => "[]", navigatorFitCameraJson: () => cameraJson,
    navigatorViewportOverlayJson: () => "{}", free: noop,
  };
  createRasterSession.mockResolvedValueOnce(session);
  const scene = {
    documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson, selectionJson: "[]",
    activeUtility: "brush", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1,
    paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, viewMode: "navigator" as const,
    editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 512, height: 512, bilinear: true } },
  };
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "raster-size", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={noop} />);
  await act(async () => {});
  const canvas = view.container.querySelector("canvas")!;
  expect([width.mock.calls.length, height.mock.calls.length]).toEqual([0, 0]);
  expect(session.attachCanvas).toHaveBeenCalledWith(canvas, size.width, size.height, 1);
  await act(async () => attached.resolve());
  const owner = observers.find(observer => observer.active)!;
  expect(owner).toBeDefined();
  expect(session.setSize).not.toHaveBeenCalled();
  for (const sample of rasterBackingStore.updates) {
    size = sample;
    vi.stubGlobal("devicePixelRatio", size.dpr);
    width.mockClear();
    height.mockClear();
    vi.mocked(session.setSize).mockClear();
    act(() => owner.notify());
    expect([width.mock.calls.length, height.mock.calls.length]).toEqual(sample.writes);
    const independent = new Vector3(size.width, size.height, 0).round().multiplyScalar(size.dpr).round();
    expect([independent.x, independent.y]).toEqual(sample.backing);
    expect([canvas.width, canvas.height]).toEqual(sample.backing);
    expect(vi.mocked(session.setSize).mock.calls).toEqual(sample.logicalResize ? [[Math.round(size.width), Math.round(size.height), size.dpr]] : []);
  }
  view.unmount();
  expect(owner.active).toBe(false);
  size = rasterBackingStore.retired;
  width.mockClear();
  height.mockClear();
  vi.mocked(session.setSize).mockClear();
  act(() => owner.notify());
  expect([width.mock.calls.length, height.mock.calls.length]).toEqual([0, 0]);
  expect(session.setSize).not.toHaveBeenCalled();
});

it("publishes viewport dimensions once per size and recipient", async () => {
  await uiI18n.changeLanguage("en");
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const first = viewportFixture[0]!;
  let size: Readonly<{ width: number; height: number }> = first;
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(() => new DOMRect(0, 0, size.width, size.height));
  const observers: (() => void)[] = [];
  vi.stubGlobal("ResizeObserver", class implements ResizeObserver {
    readonly notify: ResizeObserverCallback;
    constructor(notify: ResizeObserverCallback) {this.notify=notify;}
    observe(target: Element) {
      if (target.hasAttribute("data-surface-id")) observers.push(() => this.notify([], this));
    }
    unobserve() {}
    disconnect() {}
  });
  const scene = {
    documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]",
    activeUtility: "brush", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1,
    paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, viewMode: "composite" as const,
    editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 512, height: 512, bilinear: true } },
  };
  const sceneFor = (sample: typeof first) => ({
    type: "componentScene" as const, surfaceId: sample.window, controllerId: "raster", componentKind: "paint2d" as const,
    paint2d: { ...scene, viewMode: sample.mode },
  });
  const node = sceneFor(first);
  const argsFor = (surfaceId: string) => {
    const { x: width, y: height } = new Vector3(size.width, size.height, 0).round();
    return { surfaceId, width, height };
  };
  const initial = vi.fn();
  const current = vi.fn();
  const view = render(<Paint2dHost node={node} onAction={initial} />);
  expect(initial.mock.calls.map(([action]) => action)).toEqual([{ controllerId: node.controllerId, action: "setCompositeViewport", args: argsFor(node.surfaceId) }]);
  view.rerender(<Paint2dHost node={node} onAction={current} />);
  expect(current).not.toHaveBeenCalled();
  let latest = node;
  for (const sample of viewportFixture.slice(1)) {
    size = sample;
    latest = sceneFor(sample);
    current.mockClear();
    view.rerender(<Paint2dHost node={latest} onAction={current} />);
    act(() => observers.at(-1)!());
    if (sample.reported) {
      const args = argsFor(sample.window);
      expect([args.width, args.height]).toEqual(sample.expected);
      expect(current.mock.calls.map(([action]) => action)).toEqual([{ controllerId: latest.controllerId, action: "setCompositeViewport", args }]);
    } else {
      expect(current).not.toHaveBeenCalled();
    }
  }
  const replacement = { ...latest, controllerId: "another-raster" };
  const retired = observers.at(-1)!;
  current.mockClear();
  view.rerender(<Paint2dHost node={replacement} onAction={current} />);
  expect(current.mock.calls.map(([action]) => action)).toEqual([{ controllerId: replacement.controllerId, action: "setCompositeViewport", args: argsFor(replacement.surfaceId) }]);
  current.mockClear();
  size = rasterBackingStore.retired;
  act(() => retired());
  expect(current).not.toHaveBeenCalled();
});

function fakeRasterSession(cameraJson: string): RasterWasmSession {
  const noop = () => {};
  return {
    gpuReady: () => true, attachCanvas: vi.fn(async () => {}), setSize: vi.fn(),
    renderFrame: () => false, renderProgressJson: () => '{"pending":false,"completed":0,"total":0,"error":null}',
    cancelRender: noop, setCamera: noop, wheelScreen: noop, pointerDownScreen: noop, pointerMoveScreen: noop,
    pointerUpScreen: noop, pointerCancelScreen: noop, syncDocumentJson: noop, uploadLayerImage: noop,
    uploadRasterImageKey: noop, shareRasterImageKey: () => false, releaseRasterImageKey: noop, holdsRasterImageKey: () => true, setActiveUtility: noop, setBrushSize: noop, setBrushOpacity: noop,
    syncInteraction: noop, setCanvasThemeJson: noop, cameraJson: () => cameraJson, setViewMode: noop,
    pickTargetsAtScreenJson: () => "[]", marqueeHitsJson: vi.fn(() => "[]"), navigatorFitCameraJson: () => cameraJson,
    navigatorViewportOverlayJson: () => "{}", free: noop,
  };
}

it("the app's default layer tool selects layers with a canvas marquee", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const calls = vi.fn();
  const cameraJson = '{"x":0,"y":0,"zoom":1}';
  const session = fakeRasterSession(cameraJson);
  vi.mocked(session.marqueeHitsJson).mockReturnValue(JSON.stringify(layerPicker.hits));
  createRasterSession.mockResolvedValueOnce(session);
  const scene = {
    documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson, selectionJson: "[]",
    activeUtility: "selectLayers", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1,
    paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, viewMode: "composite" as const,
    editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 512, height: 512, bilinear: true } },
  };
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "composite", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={calls} />);
  await act(async () => {});
  const host = view.container.querySelector<HTMLElement>('[data-surface-id="composite"]')!;
  vi.spyOn(host, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 100, 100));
  const input = host.querySelector<HTMLElement>("[data-paint2d-input]")!;
  input.setPointerCapture = () => {};
  input.hasPointerCapture = () => false;
  await act(async () => {
    for (const [phase, [clientX, clientY]] of [["pointerdown", layerPicker.start], ["pointermove", layerPicker.end], ["pointerup", layerPicker.end]] as const) {
      input.dispatchEvent(new PointerEvent(phase, { bubbles: true, pointerId: 1, button: 0, clientX, clientY }));
    }
  });
  expect(session.marqueeHitsJson).toHaveBeenCalled();
  const selected = calls.mock.calls.find(([action]) => action.action === "interactionSelect")?.[0];
  expect(selected?.args).toMatchObject({ domainId: "layers" });
  expect(selected?.args.targets).toContain(layerPicker.hits[0]);
});


it("blocks Navigator recenter while its Pan projection is pending", async () => {
  await uiI18n.changeLanguage("en");
  const actions: any[] = [];
  const scene = { documentSyncJson: "{\"layers\":[]}", assetsJson: "{}", cameraJson: "{\"x\":0,\"y\":0,\"zoom\":1}", selectionJson: "[]", activeUtility: "brush", brushSize: 1, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 10, height: 10, bilinear: true } }, viewMode: "navigator" as const, compositeWindowId: "composite" };
  const register = { surfaceId: "navigator", utilityId: null, read: () => ({ value: "panCanvas", generation: 1, revision: 1, pending: false }) };
  const view = render(<WindowActiveUtilityContext.Provider value={register}><Paint2dHost node={{ type: "componentScene", surfaceId: "navigator", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={action => { actions.push(action); }} /></WindowActiveUtilityContext.Provider>);
  const input = view.getByRole("application", { name: "Raster navigator" });
  input.setPointerCapture = () => {}; input.hasPointerCapture = () => false;
  await act(async () => { for (const phase of ["pointerdown", "pointerup"]) input.dispatchEvent(new PointerEvent(phase, { bubbles: true, cancelable: true, pointerId: 1, button: 0, clientX: 10, clientY: 10 })); });
  expect(actions).toEqual([]);
});


it("delivers a Navigator press held for a pending tool once that tool has settled", async () => {
  await uiI18n.changeLanguage("en");
  const actions: any[] = [];
  let pending = true;
  const scene = { documentSyncJson: "{\"layers\":[]}", assetsJson: "{}", cameraJson: "{\"x\":0,\"y\":0,\"zoom\":1}", selectionJson: "[]", activeUtility: "brush", brushSize: 1, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 10, height: 10, bilinear: true } }, viewMode: "navigator" as const, compositeWindowId: "composite" };
  const register = { surfaceId: "navigator", utilityId: null, read: () => ({ value: null, generation: 1, revision: 1, pending }) };
  const view = render(<WindowActiveUtilityContext.Provider value={register}><Paint2dHost node={{ type: "componentScene", surfaceId: "navigator", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={action => { actions.push(action); }} /></WindowActiveUtilityContext.Provider>);
  const input = view.getByRole("application", { name: "Raster navigator" });
  input.setPointerCapture = () => {}; input.hasPointerCapture = () => false;
  await act(async () => { for (const phase of ["pointerdown", "pointerup"]) input.dispatchEvent(new PointerEvent(phase, { bubbles: true, cancelable: true, pointerId: 1, button: 0, clientX: 10, clientY: 10 })); });
  expect(actions).toEqual([]);
  pending = false;
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 64)); });
  expect(actions.map(action => action.action)).toContain("recenterComposite");
});


it("keeps an unfocused primary window of a host paintable while a spawned program has the focus", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const tools = createToolRegistersV1();
  const primary = tools.forApp(focusedProgramKeyV1({ pluginId: "raster", appId: "editor", instanceId: 1, spawnedId: null }));
  const spawned = tools.forApp(focusedProgramKeyV1({ pluginId: "raster", appId: "editor", instanceId: 2, spawnedId: "space-2" }));
  const idle = { read: () => ({ value: null, generation: 0 }) };
  const notices: string[] = [];
  const scene = { documentSyncJson: '{"layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", brushSize: 1, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 10, height: 10, bilinear: true } }, viewMode: "composite" as const };
  const show = (published: string) => {
    const readers = windowInputReadersV1(idle, primary);
    return <TransientNoticePortContext.Provider value={message => { notices.push(message); }}><WindowActiveUtilityContext.Provider value={{ surfaceId: "primary", utilityId: null, read: readers.readWindowUtility, readTool: readers.readTool }}><Paint2dHost node={{ type: "componentScene", surfaceId: "primary", controllerId: "raster", componentKind: "paint2d", paint2d: { ...scene, activeUtility: published } }} onAction={() => {}} /></WindowActiveUtilityContext.Provider></TransientNoticePortContext.Provider>;
  };
  const view = render(show("paintEraser"));
  const host = view.container.querySelector<HTMLElement>('[data-surface-id="primary"]')!;
  const input = view.getByRole("application", { name: "Image editor" });
  let delivered = 0;
  input.addEventListener("pointerdown", () => { delivered += 1; });
  input.setPointerCapture = () => {};
  const press = async () => { await act(async () => { for (const phase of ["pointerdown", "pointerup"]) input.dispatchEvent(new PointerEvent(phase, { bubbles: true, cancelable: true, pointerId: 1, button: 0 })); }); };
  spawned.write("paintBrush", null);
  await press();
  expect(delivered, "a register nobody chose never gates").toBe(1);
  primary.write("paintPencil", null);
  view.rerender(show("paintEraser"));
  await press();
  expect(delivered).toBe(1);
  await act(async () => { await new Promise(resolve => setTimeout(resolve, HELD_PRESS_RESYNC_MS + 100)); });
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 100)); });
  expect(delivered, "the press is kept and delivered").toBe(2);
  expect(host.dataset.sceneUtility).toBe("paintPencil");
  expect(notices).toEqual(["The canvas had not switched to your tool yet; it uses it now."]);
  view.rerender(show("paintPencil"));
  expect(host.dataset.sceneUtility).toBe("paintPencil");
});


it("keeps independent windows gated until each submitted utility settles", () => {
  const composite = { read: () => ({ value: null, generation: 0 }) };
  const navigator = { read: () => ({ value: null, generation: 0 }) };
  const first = beginActiveInput(composite), second = beginActiveInput(composite);
  expect(readActiveInput(composite)).toEqual({ value: null, generation: 0, revision: 2, pending: true });
  expect(readActiveInput(navigator)).toEqual({ value: null, generation: 0, revision: 0, pending: false });
  first(); first();
  expect(readActiveInput(composite).pending).toBe(true);
  second();
  expect(readActiveInput(composite)).toEqual({ value: null, generation: 0, revision: 2, pending: false });
});


it("routes each live window register through an interpreted paged surface", () => {
  const observations: unknown[] = [], actions: any[] = [];
  const Probe = ({ node, onAction }: ComponentSceneHostProps) => {
    const utility = useContext(WindowActiveUtilityContext);
    return <button onClick={() => { observations.push({ node: node.surfaceId, context: utility?.surfaceId, state: utility?.read?.(), tool: utility?.readTool?.() }); onAction({ controllerId: node.controllerId, action: "probe" }); }}>probe {node.surfaceId}</button>;
  };
  const retire = registerComponentSceneHostV1("paint-2d", () => Probe);
  try {
    const store = (surface: string) => {
      const result = new UiDocumentStore(surface);
      result.loadSnapshot({ surface, revision: 1, root: 1, nodes: [{ id: 1, key: "raster", component: { type: "surface", kind: "paint-2d", docSchema: "raster.scene@1", doc: { bytes: [] }, bindings: [] }, layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, accessibility: { label: null, description: null, live: "off", shortcut: null, hidden: false }, bindings: [], menu: null, children: [] }] } as any);
      return result;
    };
    const composite = { read: () => ({ value: "panCanvas", generation: 1 }) }, navigator = { read: () => ({ value: null, generation: 0 }) };
    const tool = { read: () => ({ value: "paintEraser", generation: 2 }) };
    const end = beginActiveInput(composite), endTool = beginActiveInput(tool);
    const view = render(<><InterpretedUiNode store={store("surface:composite")} windowId="composite" readWindowUtility={() => readActiveInput(composite)} readTool={() => readActiveInput(tool)} onAction={action => { actions.push(action); }} onIntent={() => {}} /><InterpretedUiNode store={store("surface:navigator")} windowId="navigator" readWindowUtility={() => readActiveInput(navigator)} readTool={() => readActiveInput(tool)} onAction={action => { actions.push(action); }} onIntent={() => {}} /></>);
    act(() => { view.getByText("probe surface:composite").click(); view.getByText("probe surface:navigator").click(); });
    expect(observations).toEqual([{ node: "surface:composite", context: "surface:composite", state: { value: "panCanvas", generation: 1, revision: 1, pending: true }, tool: { value: "paintEraser", generation: 2, revision: 1, pending: true } }, { node: "surface:navigator", context: "surface:navigator", state: { value: null, generation: 0, revision: 0, pending: false }, tool: { value: "paintEraser", generation: 2, revision: 1, pending: true } }]);
    expect(actions.map(action => action.provenance.windowId)).toEqual(["composite", "navigator"]);
    end(); endTool();
  } finally { cleanup(); retire(); }
});


it("gates each Composite on the app tool until its scene catches up, while Pan overrides it", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  let utility: string | null = null, overrideFor: string | null = null, tool = "paintBrush", pending = true;
  const register = { surfaceId: "composite", utilityId: null, read: () => ({ value: utility, generation: 1, revision: 1, pending: false }), readTool: () => ({ value: tool, generation: 1, revision: 1, pending }) };
  const scene = { documentSyncJson: '{"layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", activeUtility: "paintBrush", brushSize: 1, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 10, height: 10, bilinear: true } }, viewMode: "composite" as const };
  const show = (activeUtility: string) => <>{["composite", "composite-split"].map(surfaceId => <WindowActiveUtilityContext.Provider key={surfaceId} value={{...register,surfaceId,read:()=>({value:surfaceId==="composite"&&overrideFor?overrideFor:utility,generation:1,revision:1,pending:false})}}><Paint2dHost node={{ type: "componentScene", surfaceId, controllerId: "raster", componentKind: "paint2d", paint2d: { ...scene, activeUtility: surfaceId==="composite"&&overrideFor?overrideFor:activeUtility } }} onAction={() => {}} /></WindowActiveUtilityContext.Provider>)}</>;
  const view = render(show("paintBrush"));
  const hosts = [...view.container.querySelectorAll<HTMLElement>('[data-view-mode="composite"]')];
  expect(hosts).toHaveLength(2);
  const press = (host: HTMLElement) => { act(() => host.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, cancelable: true, pointerId: 1, button: 0 }))); return JSON.parse(host.dataset.utilityInput!).blocked; };
  for (const row of toolTransitions.cases) {
    utility = row.utility; tool = row.tool; pending = row.pending;
    view.rerender(show(row.scene));
    expect(hosts.map(press), JSON.stringify(row)).toEqual([row.blocked,row.blocked]);
  }
  utility=null;overrideFor="panCanvas";pending=true;
  view.rerender(show("paintBrush"));
  expect(hosts.map(press)).toEqual([false,true]);
});

it("a drag commits the camera once at release and a wheel burst at most once per frame", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const frames: FrameRequestCallback[] = [];
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => frames.push(callback));
  vi.stubGlobal("cancelAnimationFrame", () => {});
  const actions: any[] = [];
  const scene = { documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", activeUtility: "panCanvas", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 512, height: 512, bilinear: true } }, viewMode: "viewer" as const };
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "image", controllerId: "1", componentKind: "paint2d", paint2d: scene }} onAction={action => { actions.push(action); }} />);
  const input = view.getByRole("application", { name: "Raster image" });
  input.setPointerCapture = () => {};
  input.hasPointerCapture = () => false;
  await act(async () => {
    input.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 1, button: 0, clientX: 10, clientY: 10 }));
    for (let step = 1; step <= 5; step++) input.dispatchEvent(new PointerEvent("pointermove", { bubbles: true, pointerId: 1, button: 0, clientX: 10 + step, clientY: 10 }));
  });
  expect(actions).toHaveLength(0);
  await act(async () => input.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, pointerId: 1, button: 0, clientX: 15, clientY: 10 })));
  expect(actions.map(action => action.args.camera)).toEqual([{ x: -5, y: 0, zoom: 1 }]);
  await act(async () => { for (let step = 0; step < 5; step++) input.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, deltaY: -120 })); });
  expect(actions).toHaveLength(2);
  act(() => { for (const frame of frames.splice(0)) frame(0); });
  expect(actions).toHaveLength(3);
  expect(actions[2].args.camera.zoom).toBeGreaterThan(actions[1].args.camera.zoom);
  act(() => { for (const frame of frames.splice(0)) frame(0); });
  expect(actions).toHaveLength(3);
});

it("a Viewer image exposes camera navigation without editing controls", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const actions: any[] = [];
  const scene = { documentSyncJson: '{"schema":"raster.document","layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", activeUtility: "panCanvas", brushSize: 12, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 512, height: 512, bilinear: true } }, viewMode: "viewer" as const, compositeWindowId: "forged" };
  const view = render(<Paint2dHost node={{ type: "componentScene", surfaceId: "image", controllerId: "1", componentKind: "paint2d", paint2d: scene }} onAction={action => { actions.push(action); }} />);
  const input = view.getByRole("application", { name: "Raster image" });
  expect(view.queryByRole("application", { name: "Image editor" })).toBeNull();
  expect(input.getAttribute("aria-description")).toContain("Arrow keys");
  await act(async () => input.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, key: "Enter" })));
  expect(actions).toHaveLength(0);
  await act(async () => input.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, key: "ArrowRight" })));
  expect(actions[0].action).toBe("setCamera");
  input.setPointerCapture = () => {};
  input.hasPointerCapture = () => false;
  await act(async () => {
    input.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 1, button: 0, clientX: 10, clientY: 10 }));
    input.dispatchEvent(new PointerEvent("pointermove", { bubbles: true, pointerId: 1, button: 0, clientX: 20, clientY: 10 }));
    input.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, pointerId: 1, button: 0, clientX: 20, clientY: 10 }));
  });
  expect(actions.every(action => action.action === "setCamera")).toBe(true);
  expect(actions.length).toBeGreaterThan(1);
  const host = view.container.querySelector<HTMLElement>('[data-surface-id="image"]')!;
  vi.spyOn(host, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 320, 240));
  const beforeWheel = actions.length;
  await act(async () => input.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, clientX: 100, clientY: 100, deltaY: -120 })));
  expect(actions).toHaveLength(beforeWheel + 1);
  expect(actions.at(-1).action).toBe("setCamera");
});

it("gates keyboard activation until the selected tool reaches the scene", async () => {
  await uiI18n.changeLanguage("en");
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  let tool = "paintBrush", pending = true;
  const register = { surfaceId: "composite", utilityId: null, read: () => ({ value: null, generation: 1, revision: 1, pending: false }), readTool: () => ({ value: tool, generation: 1, revision: 1, pending }) };
  const scene = { documentSyncJson: '{"layers":[]}', assetsJson: "{}", cameraJson: '{"x":0,"y":0,"zoom":1}', selectionJson: "[]", activeUtility: "paintBrush", brushSize: 1, brushOpacity: 1, brushColor: "#000000", brushHardness: 1, paintTarget: "pixels" as const, maskValue: 255, fillTolerance: 24, editingOptions: { filterKind: "brightness" as const, filterAmount: 0, imageGrid: { x: 0, y: 0, width: 10, height: 10, bilinear: true } }, viewMode: "composite" as const };
  const view = render(<WindowActiveUtilityContext.Provider value={register}><Paint2dHost node={{ type: "componentScene", surfaceId: "composite", controllerId: "raster", componentKind: "paint2d", paint2d: scene }} onAction={() => {}} /></WindowActiveUtilityContext.Provider>);
  const input = view.getByRole("application", { name: "Image editor" });
  for (const row of toolTransitions.keys) {
    tool = row.tool; pending = row.pending;
    const event = new KeyboardEvent("keydown", { key: row.key, ctrlKey: "ctrl" in row && row.ctrl, bubbles: true, cancelable: true });
    act(() => input.dispatchEvent(event));
    expect(event.defaultPrevented, JSON.stringify(row)).toBe(row.blocked);
  }
});
