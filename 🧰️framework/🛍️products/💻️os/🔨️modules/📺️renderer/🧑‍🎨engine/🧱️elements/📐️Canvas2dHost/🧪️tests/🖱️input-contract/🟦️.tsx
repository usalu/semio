/** 🖱️ Mounted Canvas2d input oracle: the real host owns catalogue DOM events while the
 * installed infinite-canvas session seam owns pointer/cancel/double-click events. Both must publish
 * the shared language-neutral fixture without changing MIME text, coordinates, or modifiers. */
import focusCases from "../../../../🧪️tests/🎛️editor-controls/surface-focus.json";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createElement, type MouseEvent as ReactMouseEvent, type PointerEvent as ReactPointerEvent, type WheelEvent as ReactWheelEvent } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🖱️input-contract/🔣️.json" with { type: "json" };
import cameraProvenance from "../🧫️fixtures/🖱️input-contract/📷️provenance.json" with { type: "json" };
import cameraOwnership from "../🧫️fixtures/🖱️input-contract/📷️ownership.json" with { type: "json" };
import panFixture from "../🧫️fixtures/🖱️input-contract/🎥️pan.json" with { type: "json" };
import rasterReplacement from "../../../🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes/🔣️raster-replacement.json" with { type: "json" };
import surfaceBehavior from "@semio-tech/framework-os/modules/renderer/engine/testing/fixtures/surface-behavior.json";

import Ajv2020 from "ajv/dist/2020";
import liveNestDrag from "../🧫️fixtures/🖱️input-contract/live-nest-drag.json" with { type: "json" };
import boundaryRelease from "../🧫️fixtures/🖱️input-contract/boundary-release.json" with { type: "json" };
import pointerRoster from "../🧫️fixtures/🖱️input-contract/🎛️roster.json" with { type: "json" };
import { resolveCanvas2dWindowInput } from "../../📷️camera-owner/🟦️.ts";

import { canvasCatalogueTerminalFixture as catalogueTerminal, cataloguePointerTransferFixture as cataloguePointerTransfer, canvas2dCameraGesturesFixture as cameraGestures, uiSceneFramingFixture as framingFixture, uiArrowChordsFixture as arrowChords } from "@semio-tech/ui/testing/fixtures";
import { Tree, catalogueTreeDragController, catalogueDragFor } from "@semio-tech/ui-react";


import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import type { Canvas2dFraming } from "@semio-tech/framework";
import { mountedHost, canvasInputSessions, settle, bounds, type HostAction } from "../../🔮️oracles/🖱️mounted-input/🟦️.tsx";
import { Canvas2dHost } from "../../🟦️.tsx";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { actionSemanticsForKind, createMemoryStoragePort } from "@semio-tech/framework";
import { documentActivityForRootV1 } from "../../../📚️DocumentLibrary/🧭️session/🪟️activity/🟦️.ts";
import { wheelCameraAtScreen } from "../../📷️camera-math/🟦️.ts";
import { CAMERA_SYNC_DEBOUNCE_MS } from "../../🟢️shared/🟦️.tsx";
import { awaitCameraPublication, CameraPublicationScopeContext, allowsCanvas2dCameraSync, Canvas2dCameraSyncContext } from "../../📷️camera-owner/🟦️.ts";

describe("🖱️ Canvas2d mounted input contract", () => {
  it("uses only the addressed window's allowed canvas inputs", () => {
    type App = Parameters<typeof resolveCanvas2dWindowInput>[0];
    const actions = (ids: readonly string[]): NonNullable<App["actions"]> => ids.map(id => ({ id, label: id, iconId: "box", semantics: actionSemanticsForKind("shell"), kind: "shell", inPalette: false, args: [] }));
    for (const row of pointerRoster) {
      const windows = row.windows.map(ids => ({ actions: actions(ids) }));
      const input = resolveCanvas2dWindowInput({ windowKinds: windows, actions: actions(row.appActions) }, windows[row.target]!);
      expect([...input.pointerActions]).toEqual(row.expected);
      expect(input.catalogueDrag).toEqual(row.catalogueDrag);
    }
  });

  beforeEach(() => {
    canvasInputSessions().length = 0;
    vi.stubGlobal("ResizeObserver", class {
      observe() {} unobserve() {}
      disconnect() {}
    });
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("cancels a held surface gesture only when focus leaves the surface", async () => {
    const { host, canvas, actions } = mountedHost();
    const inside = document.createElement("button"), outside = document.createElement("button");
    host.append(inside); document.body.append(outside);
    try {
      host.focus();
      fireEvent.pointerDown(canvas, { clientX: 20, clientY: 20, button: 0 });
      await settle();
      inside.focus();
      await settle();
      expect(actions.filter(row => row.action === "canvasPointerUp")).toHaveLength(0);
      outside.focus();
      await settle();
      expect(actions.at(-1)).toMatchObject({ action: "canvasPointerUp", args: { cancelled: true } });
      const count = actions.length;
      fireEvent.pointerUp(canvas, { clientX: 30, clientY: 30, button: 0 });
      await settle();
      expect(actions).toHaveLength(count);
    } finally { outside.remove(); inside.remove(); }
  });

  it.each(focusCases)("resolves $target for a held surface in another document", async ({ target, cancel }) => {
    const { host, canvas, actions } = mountedHost();
    const frame = document.createElement("iframe"); document.body.append(frame);
    const frameDocument = frame.contentDocument!, container = host.parentElement!, parent = container.parentNode!;
    frameDocument.body.append(container);
    const inside = frameDocument.createElement("button"); host.append(inside);
    try {
      fireEvent.pointerDown(canvas, { clientX: 20, clientY: 20, button: 0 });
      await settle();
      fireEvent.blur(host, { relatedTarget: target === "none" ? null : target === "inside" ? inside : frameDocument.body });
      await settle();
      expect(actions.filter(row => row.action === "canvasPointerUp")).toHaveLength(Number(cancel));
    } finally { parent.appendChild(container); frame.remove(); }
  });

  it.each(boundaryRelease.cases)("routes $id through the shared view release", async (row) => {
    const actions: HostAction[] = [];
    const view = render(createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: row.id, controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: JSON.stringify([{ role: "meta", utility: row.utility }]) } },
      onAction: (action: HostAction) => { actions.push(action); },
    } as never));
    const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    fireEvent.pointerDown(canvas, { clientX: boundaryRelease.down[0], clientY: boundaryRelease.down[1], button: 0 });
    if (row.cancelled) fireEvent.pointerCancel(canvas);
    else fireEvent.pointerUp(canvas, { clientX: boundaryRelease.up[0], clientY: boundaryRelease.up[1] });
    await settle();
    expect(actions.at(-1)).toMatchObject({ action: row.action, args: { cancelled: row.cancelled } });
  });
  it("moves and publishes the camera from the navigator map's arrow keys", async () => {
    const actions: HostAction[] = [];
    const view = render(createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "navigator", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 2, layersJson: JSON.stringify([{ role: "meta", navigator: true }]) } },
      onAction: (action: HostAction) => { actions.push(action); },
    } as never));
    const map = await vi.waitFor(() => { const element = view.container.querySelector('[data-slot="canvas-navigator"]'); expect(element).not.toBeNull(); return element!; });
    fireEvent.keyDown(map, { key: "ArrowRight" });
    await vi.waitFor(() => expect(actions.filter(({ action }) => action === "setCamera")).toHaveLength(1));
    expect(actions.find(({ action }) => action === "setCamera")?.args?.camera).toEqual({ x: bounds.width / 20, y: 0, zoom: 2 });
  });

  it("repaints the same Canvas2d session when only its raster lane changes", async () => {
    const requested: string[] = [];
    const painted: string[] = [];
    const complete = new Map<string, () => void>();
    vi.stubGlobal("Image", class {
      src = "";
      complete = true;
      naturalWidth = 1;
      naturalHeight = 1;
      decode(): Promise<void> {
        requested.push(this.src);
        return new Promise(resolve => complete.set(this.src, resolve));
      }
    });
    const layersJson = JSON.stringify([
      { id: "meta:utility", role: "meta", rasterOwner: rasterReplacement.owner },
      { id: "image", image: { assetId: rasterReplacement.asset, width: 10, height: 10 } },
    ]);
    const update = () => undefined;
    const host = (source: string) => createElement(Canvas2dHost, {
      node: {
        type: "componentScene", surfaceId: rasterReplacement.surface, controllerId: "owner", componentKind: "canvas-2d",
        canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson, rasterSourcesJson: JSON.stringify([[rasterReplacement.asset, source]]) },
      },
      onAction: update,
    } as never);
    const baseline = rasterReplacement.baseline;
    const sharp = rasterReplacement.detail + "AQ==";
    const view = render(host(baseline));
    const [session] = canvasInputSessions() as JsonLayersCanvasSession[];
    const context = new Proxy({
      drawImage(image: HTMLImageElement) { if (typeof image.src === "string") painted.push(image.src); },
      getTransform: () => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 }),
    }, { get: (target, key) => Reflect.get(target, key) ?? (() => {}) });
    const canvas = { width: 100, height: 100, ownerDocument: { defaultView: null }, closest: () => null, getContext: () => context } as unknown as HTMLCanvasElement;
    try {
      await session!.attachCanvas(canvas, 100, 100, 1);
      expect(requested).toEqual([baseline]);
      complete.get(baseline)!();
      await vi.waitFor(() => expect(painted).toContain(baseline));
      painted.length = 0;
      view.rerender(host(sharp));
      expect(canvasInputSessions()).toEqual([session]);
      expect(requested).toEqual([baseline, sharp]);
      expect(painted).toEqual([baseline]);
      complete.get(sharp)!();
      await vi.waitFor(() => expect(painted.at(-1)).toBe(sharp));
    } finally {
      session?.detachGpu();
      view.unmount();
    }
  });

  it("keeps a mounted Nest-shaped drag ordered across a live canvas publication", async () => {
    const actions: HostAction[] = [], callbacks: number[] = [];
    const tree = (layers: readonly object[], generation: number) => createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: liveNestDrag.surface, controllerId: liveNestDrag.controller, componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: liveNestDrag.zoom, layersJson: JSON.stringify(layers) } },
      onAction: (action: HostAction) => { actions.push(action); callbacks.push(generation); },
    } as never);
    const view = render(tree(liveNestDrag.before, 0));
    const canvas = view.container.querySelector<HTMLCanvasElement>('[data-testid="canvas-input"]')!;
    canvas.getBoundingClientRect = () => bounds;
    const sessions = canvasInputSessions(), session = sessions.at(-1);
    fireEvent.pointerDown(canvas, { pointerId: 7, button: 0, buttons: 1, clientX: liveNestDrag.down.screen[0], clientY: liveNestDrag.down.screen[1] });
    await settle();
    view.rerender(tree(liveNestDrag.after, 1));
    expect(canvasInputSessions().at(-1)).toBe(session);
    fireEvent.pointerMove(canvas, { pointerId: 7, buttons: 1, clientX: liveNestDrag.up.screen[0], clientY: liveNestDrag.up.screen[1] });
    await settle();
    fireEvent.pointerUp(canvas, { pointerId: 7, button: 0, clientX: liveNestDrag.up.screen[0], clientY: liveNestDrag.up.screen[1] });
    await settle();
    const events = actions.filter(({ action }) => action === "canvasPointerDown" || action === "canvasPointerMove" || action === "canvasPointerUp");
    expect(events.map(({ action }) => action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
    expect(callbacks).toEqual([0, 1, 1]);
    expect(events[0]).toMatchObject({ controllerId: liveNestDrag.controller, args: { worldX: liveNestDrag.down.world[0], worldY: liveNestDrag.down.world[1] } });
    expect(events[2]).toMatchObject({ controllerId: liveNestDrag.controller, args: { worldX: liveNestDrag.up.world[0], worldY: liveNestDrag.up.world[1], cancelled: false } });
  });

  it("cancels the focused canvas gesture on Escape", async () => {
    const { actions, canvas } = mountedHost();
    fireEvent.pointerDown(canvas, { clientX: fixture.pointer.down.x, clientY: fixture.pointer.down.y, button: 0 });
    fireEvent.keyDown(canvas.parentElement!, { key: "Escape" });
    fireEvent.pointerUp(canvas, { clientX: fixture.pointer.down.x, clientY: fixture.pointer.down.y });
    await settle();
    expect(actions.map(({ action }) => action)).toEqual(["canvasPointerDown", "canvasPointerUp"]);
    expect(actions[1]?.args?.cancelled).toBe(true);
  });
  it("cancels a boundary drag before a shell Escape capture", async () => {
    const actions: HostAction[] = [];
    const view = render(createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "boundary", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: JSON.stringify([{ role: "meta", utility: "editBoundary" }]) } },
      onAction: (action: HostAction) => { actions.push(action); },
    } as never));
    const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    const shell = vi.fn((event: KeyboardEvent) => event.stopPropagation());
    document.addEventListener("keydown", shell, true);
    try {
      fireEvent.pointerDown(canvas, { clientX: 30, clientY: 30, button: 0 });
      fireEvent.keyDown(canvas.parentElement!, { key: "Escape" });
      fireEvent.pointerUp(canvas, { clientX: 50, clientY: 30 });
      await settle();
      expect(shell).not.toHaveBeenCalled();
      expect(actions.filter(row => row.action === "canvasPointerUp")).toMatchObject([{ args: { cancelled: true } }]);
    } finally { document.removeEventListener("keydown", shell, true); }
  });
  it("cancels a region draft with Escape between clicks", async () => {
    const actions: HostAction[] = [];
    const view = render(createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "region-draft", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: JSON.stringify([{ role: "meta", utility: "drawRegion" }]) } },
      onAction: (action: HostAction) => { actions.push(action); },
    } as never));
    const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    fireEvent.pointerDown(canvas, { clientX: 30, clientY: 30, button: 0 });
    fireEvent.pointerUp(canvas, { clientX: 30, clientY: 30 });
    await settle();
    fireEvent.keyDown(canvas.parentElement!, { key: "Escape" });
    await settle();
    expect(actions.at(-1)).toMatchObject({ action: "canvasPointerUp", args: { cancelled: true } });
  });
  it("starts no canvas gesture for a secondary press, which belongs to the context menu", async () => {
    const { actions, canvas } = mountedHost();
    const at = { clientX: fixture.pointer.down.x, clientY: fixture.pointer.down.y, button: 2 };
    fireEvent.pointerDown(canvas, at);
    fireEvent.pointerUp(canvas, at);
    await settle();
    expect(actions.filter(({ action }) => action === "canvasPointerDown" || action === "canvasPointerUp")).toEqual([]);
  });

  it("preserves all four modifiers and publishes one cancelled terminal action", async () => {
    const { actions, canvas } = mountedHost();
    fireEvent.pointerDown(canvas, {
      clientX: fixture.pointer.down.x,
      clientY: fixture.pointer.down.y,
      button: fixture.pointer.down.button,
      shiftKey: fixture.pointer.down.modifiers.shift,
      ctrlKey: fixture.pointer.down.modifiers.ctrl,
      metaKey: fixture.pointer.down.modifiers.meta,
      altKey: fixture.pointer.down.modifiers.alt,
    });
    fireEvent.pointerCancel(canvas);
    await settle();
    expect(actions.map(({ action }) => action)).toEqual(["canvasPointerDown", "canvasPointerUp"]);
    expect(actions[0]).toEqual({
      controllerId: fixture.surface.controllerId,
      action: "canvasPointerDown",
      args: {
        surfaceId: fixture.surface.id,
        x: fixture.pointer.down.x,
        y: fixture.pointer.down.y,
        button: fixture.pointer.down.button,
        ...fixture.pointer.down.modifiers,
        width: fixture.surface.width,
        height: fixture.surface.height,
        worldX: fixture.pointer.down.world.x,
        worldY: fixture.pointer.down.world.y,
      },
    });
    expect(actions[1]?.args).toEqual({
      surfaceId: fixture.surface.id,
      x: fixture.pointer.cancel.x,
      y: fixture.pointer.cancel.y,
      shift: false,
      ctrl: false,
      meta: false,
      alt: false,
      width: fixture.surface.width,
      height: fixture.surface.height,
      worldX: fixture.pointer.cancel.world.x,
      worldY: fixture.pointer.cancel.world.y,
      cancelled: true,
    });
  });

  it("matches the Draw terminal receipt, stale continuation, and fresh-gesture policy", async () => {
    const law = surfaceBehavior.cases.find(({ id }) => id === "draw-canvas2d")!;
    const surface = { id: "draw.surface.behavior", controllerId: law.controllerId, width: 800, height: 600 };
    const { actions, canvas } = mountedHost(surface);
    fireEvent.pointerDown(canvas, { pointerId: 7, button: 0, clientX: law.points.down.x, clientY: law.points.down.y });
    fireEvent.pointerMove(canvas, { pointerId: 7, buttons: 1, clientX: law.points.move.x, clientY: law.points.move.y });
    fireEvent.pointerCancel(canvas, { pointerId: 7, clientX: law.points.terminal.x, clientY: law.points.terminal.y });
    await settle();
    expect(actions.map(({ action }) => action)).toEqual([...law.acceptedBeforeCancel.map(({ action }) => action), law.publishedOnCancel[0]!.action]);
    expect(actions.at(-1)?.args?.cancelled).toBe(true);

    const cancelledCount = actions.length;
    fireEvent.pointerMove(canvas, { pointerId: 7, buttons: 1, clientX: law.points.move.x + 20, clientY: law.points.move.y + 20 });
    fireEvent.pointerUp(canvas, { pointerId: 7, button: 0, clientX: law.points.terminal.x + 20, clientY: law.points.terminal.y + 20 });
    fireEvent.pointerCancel(canvas, { pointerId: 7 });
    await settle();
    expect(actions).toHaveLength(cancelledCount);

    fireEvent.pointerDown(canvas, { pointerId: 8, button: 0, clientX: law.points.down.x, clientY: law.points.down.y });
    fireEvent.pointerMove(canvas, { pointerId: 8, buttons: 1, clientX: law.points.move.x, clientY: law.points.move.y });
    fireEvent.pointerUp(canvas, { pointerId: 8, button: 0, clientX: law.points.terminal.x, clientY: law.points.terminal.y });
    await settle();
    expect(actions.slice(cancelledCount).map(({ action }) => action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
    expect(actions.at(-1)?.args?.cancelled).toBe(false);
  });

  it("pans on a left drag and a right drag only when the meta layer says so, swallows the menu after a right pan, and still picks on a left click", async () => {
    let mounted = mountedHost();
    let { actions, canvas } = mounted;
    let session = canvasInputSessions().at(-1);
    const camera = () => (session as any).camera as { x: number; y: number };
    const drag = (button: number, buttons: number, dx: number, modifiers: Record<string, boolean> = {}) => {
      fireEvent.pointerDown(canvas, { pointerId: 1, button, buttons, clientX: 100, clientY: 100, ...modifiers });
      fireEvent.pointerMove(canvas, { pointerId: 1, buttons, clientX: 100 + dx, clientY: 100, ...modifiers });
      fireEvent.pointerUp(canvas, { pointerId: 1, button, clientX: 100 + dx, clientY: 100, ...modifiers });
    };
    const before = camera().x;
    drag(0, 1, 40);
    await settle();
    expect(camera().x).toBe(before);
    expect(actions.map(({ action }) => action)).toContain("canvasPointerDown");
    mounted.unmount();
    mounted = mountedHost(undefined, undefined, undefined, undefined, undefined, JSON.stringify(panFixture.layers));
    ({ actions, canvas } = mounted);
    session = canvasInputSessions().at(-1);
    drag(0, 1, panFixture.dragPixels);
    await settle();
    expect(camera().x).toBe(panFixture.expectedLeftX);
    expect(actions).toEqual([]);
    drag(0, 1, 40, { shiftKey: true });
    await settle();
    expect(actions.map(({ action }) => action)).toContain("canvasPointerDown");
    actions.length = 0;
    const panned = camera().x;
    drag(2, 2, 40);
    await settle();
    expect(camera().x).toBe(panFixture.expectedRightX);
    expect(camera().x).toBeLessThan(panned);
    expect((session as any).consumeRightDragged()).toBe(true);
    expect((session as any).consumeRightDragged()).toBe(false);
    fireEvent.pointerDown(canvas, { pointerId: 2, button: 0, buttons: 1, clientX: 50, clientY: 50 });
    fireEvent.pointerUp(canvas, { pointerId: 2, button: 0, clientX: 50, clientY: 50 });
    await settle();
    expect(actions.map(({ action }) => action)).toEqual(["setCamera", "canvasPointerDown", "canvasPointerUp"]);
  });

  it("preserves catalogue MIME data and surface coordinates through drag-over and terminal leave/drop", async () => {
    const { actions, host } = mountedHost();
    const dataTransfer = {
      types: fixture.catalogue.types,
      getData: (mime: string) => (mime === fixture.catalogue.mime ? fixture.catalogue.rawPayload : "Catalogue item"),
    };
    for (const type of ["dragover", "drop"]) {
      const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: fixture.catalogue.point.x, clientY: fixture.catalogue.point.y });
      Object.defineProperty(event, "dataTransfer", { value: dataTransfer });
      host.dispatchEvent(event);
    }
    await settle();
    expect(actions).toEqual([
      {
        controllerId: fixture.surface.controllerId,
        action: "canvasDragOver",
        args: {
          surfaceId: fixture.surface.id,
          x: fixture.catalogue.point.x,
          y: fixture.catalogue.point.y,
          width: fixture.surface.width,
          height: fixture.surface.height,
          types: fixture.catalogue.types,
        },
      },
      {
        controllerId: fixture.surface.controllerId,
        action: "canvasDragLeave",
        args: { surfaceId: fixture.surface.id },
      },
      {
        controllerId: fixture.surface.controllerId,
        action: "canvasDrop",
        args: {
          surfaceId: fixture.surface.id,
          x: fixture.catalogue.point.x,
          y: fixture.catalogue.point.y,
          width: fixture.surface.width,
          height: fixture.surface.height,
          dragData: fixture.catalogue.rawPayload,
        },
      },
    ]);
  });

  it("keeps the exact world point under an off-centre wheel anchor and clamps both zoom limits", () => {
    const { initialCamera, anchor, zoomInDeltaY, zoomOutDeltaY, zoomInFactor, zoomOutFactor, zoomMinimum, zoomMaximum } = cameraGestures.wheel;
    const { width, height } = cameraGestures.surface;
    const world = {
      x: (anchor.x - width * 0.5) / initialCamera.zoom + initialCamera.x,
      y: (anchor.y - height * 0.5) / initialCamera.zoom + initialCamera.y,
    };
    const zoomedIn = wheelCameraAtScreen(initialCamera, anchor.x, anchor.y, zoomInDeltaY, width, height);
    expect(zoomedIn.zoom).toBe(initialCamera.zoom * zoomInFactor);
    expect((anchor.x - width * 0.5) / zoomedIn.zoom + zoomedIn.x).toBe(world.x);
    expect((anchor.y - height * 0.5) / zoomedIn.zoom + zoomedIn.y).toBe(world.y);
    expect(wheelCameraAtScreen(initialCamera, anchor.x, anchor.y, zoomOutDeltaY, width, height).zoom).toBe(initialCamera.zoom * zoomOutFactor);
    expect(wheelCameraAtScreen({ ...initialCamera, zoom: zoomMinimum }, anchor.x, anchor.y, zoomOutDeltaY, width, height).zoom).toBe(zoomMinimum);
    expect(wheelCameraAtScreen({ ...initialCamera, zoom: zoomMaximum }, anchor.x, anchor.y, zoomInDeltaY, width, height).zoom).toBe(zoomMaximum);
  });

  it("restores the off-centre camera after opposite wheel notches", () => {
    const { initialCamera, anchor, zoomInDeltaY, zoomOutDeltaY, roundTripPairs, roundTripTolerance } = cameraGestures.wheel;
    const { width, height } = cameraGestures.surface;
    for (const deltas of [[zoomInDeltaY, zoomOutDeltaY], [zoomOutDeltaY, zoomInDeltaY]]) {
      let camera = initialCamera;
      for (let pair = 0; pair < roundTripPairs; pair++) {
        for (const delta of deltas) camera = wheelCameraAtScreen(camera, anchor.x, anchor.y, delta, width, height);
      }
      for (const key of ["x", "y", "zoom"] as const) expect(Math.abs(camera[key] - initialCamera[key])).toBeLessThan(roundTripTolerance);
    }
  });

  it("does not publish wheel turns beyond either zoom limit", async () => {
    vi.useFakeTimers();
    try {
      const { zoomMinimum, zoomMaximum, zoomInDeltaY, zoomOutDeltaY, expectedAction } = cameraGestures.wheel;
      for (const [zoom, clampedDelta, otherDelta] of [[zoomMinimum, zoomOutDeltaY, zoomInDeltaY], [zoomMaximum, zoomInDeltaY, zoomOutDeltaY]] as const) {
        const surface = cameraGestures.surface;
        const initialCamera = { x: 0.123456789123, y: 0.987654321234, zoom };
        const { actions, canvas, unmount } = mountedHost(surface, undefined, undefined, initialCamera);
        const session = canvasInputSessions().at(-1) as JsonLayersCanvasSession;
        session.setSize(surface.width, surface.height, 1);
        const turn = (deltaY: number) => canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 31, clientY: 33, deltaY }));
        for (let count = 0; count < 10; count++) turn(clampedDelta);
        await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
        expect(actions.filter(({ action }) => action === expectedAction)).toEqual([]);
        expect(wheelCameraAtScreen(initialCamera, 31, 33, clampedDelta, surface.width, surface.height)).toEqual(initialCamera);
        turn(otherDelta);
        await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
        expect(actions.filter(({ action }) => action === expectedAction)).toHaveLength(1);
        unmount();
      }
    } finally { vi.useRealTimers(); }
  });

  it("publishes the mounted host's exact cursor-anchored wheel camera once after settling", async () => {
    vi.useFakeTimers();
    try {
      const { initialCamera, anchor, zoomInDeltaY, expectedAction } = cameraGestures.wheel;
      const { actions, canvas } = mountedHost(cameraGestures.surface, undefined, undefined, initialCamera);
      canvasInputSessions().at(-1)?.setSize(cameraGestures.surface.width, cameraGestures.surface.height, 1);
      canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: anchor.x, clientY: anchor.y, deltaY: zoomInDeltaY }));
      expect(actions).toEqual([]);
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS - 1);
      expect(actions).toEqual([]);
      await vi.advanceTimersByTimeAsync(1);
      expect(actions).toEqual([{
        controllerId: cameraGestures.surface.controllerId,
        action: expectedAction,
        provenance: { windowId: null, causedBy: null, origin: cameraProvenance.wheel },
        args: {
          surfaceId: cameraGestures.surface.id,
          camera: wheelCameraAtScreen(initialCamera, anchor.x, anchor.y, zoomInDeltaY, cameraGestures.surface.width, cameraGestures.surface.height),
        },
      }]);
    } finally {
      vi.useRealTimers();
    }
  });

  it.each(cameraGestures.wheelBursts)("applies every $id wheel event in order and publishes one settled camera", async row => {
    vi.useFakeTimers();
    try {
      const { initialCamera, anchor, expectedAction } = cameraGestures.wheel;
      const { width, height } = cameraGestures.surface;
      const expected = row.deltas.reduce((camera, deltaY) => wheelCameraAtScreen(camera, anchor.x, anchor.y, deltaY, width, height), initialCamera);
      expect(expected.zoom).toBe(initialCamera.zoom * row.expectedFactors[0] * row.expectedFactors[1]);
      if (row.id === "zoom-in-then-out-events") expect(expected.zoom).toBeCloseTo(initialCamera.zoom, 12);
      const { actions, canvas } = mountedHost(cameraGestures.surface, undefined, undefined, initialCamera);
      canvasInputSessions().at(-1)?.setSize(width, height, 1);
      for (const deltaY of row.deltas) {
        canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: anchor.x, clientY: anchor.y, deltaY }));
      }
      expect(actions).toEqual([]);
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      const cameraActions = actions.filter(({ action }) => action === expectedAction);
      expect(cameraActions).toHaveLength(row.expectedActionCount);
      expect(cameraActions[0]?.args?.camera).toEqual(expected);
    } finally {
      vi.useRealTimers();
    }
  });

  it("releases every sequentially closed Canvas window beyond the retained surface capacity", async () => {
    vi.useFakeTimers();
    try {
      const law = cameraGestures.sequentialWindowLifetime;
      const retiredActions: HostAction[][] = [];
      for (let index = 0; index < law.mountCount; index += 1) {
        const surface = { ...cameraGestures.surface, id: `sequential-canvas-window-${index}` };
        const { actions, canvas, unmount } = mountedHost(surface, undefined, undefined, cameraGestures.wheel.initialCamera);
        expect(document.querySelectorAll(".semio-canvas-2d-host")).toHaveLength(law.maximumLiveWindows);
        canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: surface.width / 2, clientY: surface.height / 2, deltaY: cameraGestures.wheel.zoomInDeltaY }));
        retiredActions.push(actions);
        unmount();
        expect(document.querySelectorAll(".semio-canvas-2d-host")).toHaveLength(law.liveWindowsAfterClose);
      }
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect(retiredActions.flat().filter(({ action }) => action === cameraGestures.wheel.expectedAction)).toHaveLength(law.retiredDeadlineActions);
    } finally {
      vi.useRealTimers();
    }
  });

  it("keeps sibling Canvas cameras independent under one document surface identity", async () => {
    vi.useFakeTimers();
    try {
      const law = cameraGestures.siblingWindowLifetime;
      const mounted = law.cameras.map(camera => mountedHost(cameraGestures.surface, undefined, undefined, camera));
      for (const session of canvasInputSessions()) session.setSize(cameraGestures.surface.width, cameraGestures.surface.height, 1);
      const wheel = (canvas: HTMLCanvasElement) => canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 200, clientY: 150, deltaY: cameraGestures.wheel.zoomInDeltaY }));
      for (const { canvas } of mounted) wheel(canvas);
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      mounted.forEach(({ actions }, index) => {
        expect(actions).toHaveLength(1);
        expect(actions[0]?.args?.camera).toEqual({ ...law.cameras[index], zoom: law.expectedZooms[index] });
      });
      mounted[0]!.actions.length = 0;
      mounted[0]!.unmount();
      wheel(mounted[1]!.canvas);
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect(mounted[0]!.actions).toHaveLength(law.retiredActions);
      expect((mounted[1]!.actions.at(-1)?.args?.camera as { zoom: number }).zoom).toBeCloseTo(law.survivingZoom);
    } finally {
      vi.useRealTimers();
    }
  });

  it("silently retires an active Canvas gesture when its window unmounts", async () => {
    const law = cameraGestures.sequentialWindowLifetime;
    const { actions, canvas, unmount } = mountedHost();
    fireEvent.pointerDown(canvas, { clientX: 10, clientY: 10, button: 0 });
    await settle();
    expect(actions.map(({ action }) => action)).toEqual(law.activeGestureActions);
    actions.length = 0;
    unmount();
    fireEvent.pointerCancel(canvas);
    fireEvent.pointerUp(canvas, { clientX: 10, clientY: 10, button: 0 });
    await settle();
    expect(actions).toHaveLength(law.closedGestureActions);
  });

  it("keeps same-key camera ownership and retires every replaced or removed debounce", async () => {
    vi.useFakeTimers();
    try {
      const [initial, refreshed, replacement] = cameraGestures.mountLifetime.steps;
      const actionsA: HostAction[] = [];
      const actionsB: HostAction[] = [];
      const onActionA = (action: HostAction) => {
        actionsA.push(action);
        return Promise.resolve();
      };
      const onActionB = (action: HostAction) => {
        actionsB.push(action);
        return Promise.resolve();
      };
      const host = (key: string, authoredZoom: number, onAction: (action: HostAction) => Promise<void>) =>
        createElement(Canvas2dHost, {
          key,
          node: {
            type: "componentScene",
            surfaceId: cameraGestures.surface.id,
            controllerId: cameraGestures.surface.controllerId,
            componentKind: "canvas-2d",
            canvas2d: { cameraX: 0, cameraY: 0, zoom: authoredZoom, layersJson: "[]" },
          },
          onAction,
        } as never);
      const view = render(host(initial.key, initial.authoredZoom, onActionA));
      const canvas = () => view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
      const wheel = () => {
        canvas().getBoundingClientRect = () => bounds;
        canvas().dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: fixture.surface.width / 2, clientY: fixture.surface.height / 2, deltaY: cameraGestures.wheel.zoomInDeltaY }));
      };

      wheel();
      view.rerender(host(refreshed.key, refreshed.authoredZoom, onActionA));
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect((actionsA.at(-1)?.args?.camera as { readonly zoom: number }).zoom).toBeCloseTo(initial.expectedZoom, 12);

      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect((actionsA.at(-1)?.args?.camera as { readonly zoom: number }).zoom).toBeCloseTo(refreshed.expectedZoom, 12);

      wheel();
      const retiredCount = actionsA.length;
      view.rerender(host(replacement.key, replacement.authoredZoom, onActionB));
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect(actionsA.length - retiredCount).toBe(cameraGestures.mountLifetime.retiredDeadlineActions);

      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect((actionsB.at(-1)?.args?.camera as { readonly zoom: number }).zoom).toBeCloseTo(replacement.expectedZoom, 12);

      wheel();
      const removedCount = actionsB.length;
      view.unmount();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect(actionsB.length - removedCount).toBe(cameraGestures.mountLifetime.removedCameraActions);
    } finally {
      vi.useRealTimers();
    }
  });

  it("acknowledges local cameras before adopting a later authoritative camera", async () => {
    vi.useFakeTimers();
    try {
      const schema = (await import("../🧫️fixtures/🖱️input-contract/📷️ack.schema.json", { with: { type: "json" } })).default;
      const law = (await import("../🧫️fixtures/🖱️input-contract/📷️ack.json", { with: { type: "json" } })).default;
      expect(new Ajv2020().compile(schema)(law)).toBe(true);
      expect(law.firstZoom).toBeCloseTo(law.initialZoom * 1.1, 12);
      expect(law.secondZoom).toBeCloseTo(law.firstZoom * 1.1, 12);
      expect(law.postExternalZoom).toBeCloseTo(law.externalZoom * 1.1, 12);
      const actions: HostAction[] = [];
      const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
      const host = (zoom: number) => createElement(Canvas2dHost, {
        node: { type: "componentScene", surfaceId: cameraGestures.surface.id, controllerId: cameraGestures.surface.controllerId, componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom, layersJson: "[]" } }, onAction,
      } as never);
      const view = render(host(law.initialZoom));
      const wheel = () => {
        const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
        canvas.getBoundingClientRect = () => bounds;
        canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: fixture.surface.width / 2, clientY: fixture.surface.height / 2, deltaY: cameraGestures.wheel.zoomInDeltaY }));
      };
      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      wheel();
      view.rerender(host(law.firstZoom));
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect((actions.at(-1)?.args?.camera as { zoom: number }).zoom).toBeCloseTo(law.secondZoom, 12);
      view.rerender(host((actions.at(-1)?.args?.camera as { zoom: number }).zoom));
      view.rerender(host(law.externalZoom));
      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect((actions.at(-1)?.args?.camera as { zoom: number }).zoom).toBeCloseTo(law.postExternalZoom, 12);
      view.unmount();
    } finally { vi.useRealTimers(); }
  });

  it("preserves a same-key scene refresh and resets that key after a real component remount", async () => {
    vi.useFakeTimers();
    try {
      const law = cameraGestures.sameKeySceneRemount;
      const actions: HostAction[] = [];
      const onAction = (action: HostAction) => {
        actions.push(action);
        return Promise.resolve();
      };
      const host = (authoredZoom: number) =>
        createElement(Canvas2dHost, {
          key: law.key,
          node: {
            type: "componentScene",
            surfaceId: cameraGestures.surface.id,
            controllerId: cameraGestures.surface.controllerId,
            componentKind: "canvas-2d",
            canvas2d: { cameraX: 0, cameraY: 0, zoom: authoredZoom, layersJson: "[]" },
          },
          onAction,
        } as never);
      const view = render(host(law.initialAuthoredZoom));
      const wheel = () => {
        const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
        canvas.getBoundingClientRect = () => bounds;
        canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: fixture.surface.width / 2, clientY: fixture.surface.height / 2, deltaY: cameraGestures.wheel.zoomInDeltaY }));
      };

      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      view.rerender(host(law.refreshAuthoredZoom));
      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect((actions.at(-1)?.args?.camera as { readonly zoom: number }).zoom).toBeCloseTo(law.expectedRefreshZoom, 12);

      wheel();
      const retiredCount = actions.length;
      view.rerender(createElement("div", { key: law.key, "data-component": law.intermediateComponent }));
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect(actions.length - retiredCount).toBe(law.retiredDeadlineActions);

      view.rerender(host(law.remountAuthoredZoom));
      const remountedCount = actions.length;
      wheel();
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      expect(actions.length - remountedCount).toBe(law.remountedCameraActions);
      expect((actions.at(-1)?.args?.camera as { readonly zoom: number }).zoom).toBeCloseTo(law.expectedRemountZoom, 12);
    } finally {
      vi.useRealTimers();
    }
  });

  it.each(cameraGestures.panCases.filter(({ id }) => id !== "primary-active-pan"))("matches the mounted React $id button contract", async row => {
    vi.useFakeTimers();
    try {
      const meta = [{ role: "meta", utility: row.activeUtility, ...("secondaryPresses" in row ? { secondaryPresses: row.secondaryPresses } : {}) }];
      const { actions, canvas } = mountedHost(cameraGestures.surface, undefined, undefined, cameraGestures.wheel.initialCamera, null, JSON.stringify(meta));
      fireEvent.pointerDown(canvas, { clientX: row.start.x, clientY: row.start.y, button: row.button });
      fireEvent.pointerMove(canvas, { clientX: row.end.x, clientY: row.end.y, button: row.button });
      fireEvent.pointerUp(canvas, { clientX: row.end.x, clientY: row.end.y, button: row.button });
      await settle();
      expect(actions.filter(({ action }) => action !== cameraGestures.wheel.expectedAction).map(({ action }) => action)).toEqual(row.expectedActions);
      await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
      const cameraActions = actions.filter(({ action }) => action === cameraGestures.wheel.expectedAction);
      expect(cameraActions).toHaveLength(row.expectedCameraAction ? 1 : 0);
      if (row.expectedCameraAction) expect(cameraActions[0]?.args?.camera).toEqual(row.expectedCamera);
    } finally {
      vi.useRealTimers();
    }
  });

  it("owns the declared MIME roster until pointer cancellation and keeps native drag separate", () => {
    const row = cataloguePointerTransfer.cases[0]!;
    const controller = catalogueTreeDragController(cataloguePointerTransfer.mime);
    const types = [...row.types];
    controller.pointerPaletteDrag?.begin(row.rawPayload, types, 1);
    types.length = 0;
    expect(catalogueDragFor().pointer()).toEqual({ payload: row.rawPayload, types: row.types });
    controller.pointerPaletteDrag?.cancel();
    expect(catalogueDragFor().pointer()).toBeNull();
    controller.onDragStart?.({ items: [], section: { id: "catalogue" }, sourceItem: { id: "source", label: "source", dragData: { [cataloguePointerTransfer.mime]: row.rawPayload } } });
    expect(catalogueDragFor().pointer()).toBeNull();
    controller.onDragEnd?.({ items: [], section: { id: "catalogue" }, sourceItem: { id: "source", label: "source" } });
  });

  it("does not accept catalogue input in a read-only canvas window", async () => {
    const row = cataloguePointerTransfer.cases.find(candidate => candidate.terminal === "up")!;
    const surface = cataloguePointerTransfer.surface;
    const { actions, host } = mountedHost(surface, undefined, undefined, undefined, { pointerActions: new Set(), catalogueDrag: false, escape: false, textHover: false, camera: false });
    const point = { clientX: surface.left + surface.width / 2, clientY: surface.top + surface.height / 2, pointerId: 7 };
    const dataTransfer = { types: row.types, getData: () => row.rawPayload };
    const controller = catalogueTreeDragController(cataloguePointerTransfer.mime);
    controller.pointerPaletteDrag?.begin(row.rawPayload, row.types, point.pointerId);
    try {
      fireEvent.pointerMove(window, point);
      fireEvent.pointerUp(window, point);
      fireEvent.dragOver(host, { ...point, dataTransfer });
      host.dispatchEvent(new Event("dragleave", { bubbles: true }));
      fireEvent.drop(host, { ...point, dataTransfer });
      await settle();
      expect(actions).toEqual([]);
    } finally {
      controller.pointerPaletteDrag?.cancel();
    }
  });

  it.each(cataloguePointerTransfer.cases)("routes $id pointer catalogue ownership through the mounted canvas host", async row => {
    const { actions } = mountedHost(cataloguePointerTransfer.surface);
    const controller = catalogueTreeDragController(cataloguePointerTransfer.mime);
    controller.pointerPaletteDrag?.begin(row.rawPayload, row.types, 7);
    for (const point of row.moves) {
      fireEvent.pointerMove(window, { clientX: point.x, clientY: point.y, pointerId: 7 });
    }
    if (row.terminal === "up") {
      fireEvent.pointerUp(window, { clientX: row.terminalPoint.x, clientY: row.terminalPoint.y, pointerId: 7 });
    } else {
      fireEvent.pointerCancel(window, { clientX: row.terminalPoint.x, clientY: row.terminalPoint.y, pointerId: 7 });
    }
    controller.pointerPaletteDrag?.cancel();
    await settle();
    expect(actions.map(({ action }) => action)).toEqual(row.expectedActions);
    const over = actions.find(action => action.action === "canvasDragOver");
    if (over) {
      const firstInside = row.moves.find(point => point.x >= cataloguePointerTransfer.surface.left && point.x <= cataloguePointerTransfer.surface.left + cataloguePointerTransfer.surface.width && point.y >= cataloguePointerTransfer.surface.top && point.y <= cataloguePointerTransfer.surface.top + cataloguePointerTransfer.surface.height);
      expect(over.args).toEqual({
        surfaceId: cataloguePointerTransfer.surface.id,
        x: (firstInside?.x ?? 0) - cataloguePointerTransfer.surface.left,
        y: (firstInside?.y ?? 0) - cataloguePointerTransfer.surface.top,
        width: cataloguePointerTransfer.surface.width,
        height: cataloguePointerTransfer.surface.height,
        types: row.types,
      });
    }
    const drop = actions.find(action => action.action === "canvasDrop");
    if (drop) {
      expect(drop.args).toEqual({
        surfaceId: cataloguePointerTransfer.surface.id,
        x: row.terminalPoint.x - cataloguePointerTransfer.surface.left,
        y: row.terminalPoint.y - cataloguePointerTransfer.surface.top,
        width: cataloguePointerTransfer.surface.width,
        height: cataloguePointerTransfer.surface.height,
        dragData: row.rawPayload,
      });
    }
  });

  it("preserves preview-before-terminal order when the real Catalogue threshold move reaches Canvas first", async () => {
    const row = cataloguePointerTransfer.cases[0]!;
    const point = row.moves[0]!;
    const { actions } = mountedHost(cataloguePointerTransfer.surface, undefined, { mime: cataloguePointerTransfer.mime, rawPayload: row.rawPayload, types: row.types });
    const handle = document.querySelector('#catalogue-pointer-source [data-slot="drag-handle"]') as HTMLElement | null;
    expect(handle).not.toBeNull();
    fireEvent.pointerDown(handle!, { button: 0, clientX: 8, clientY: 8, pointerId: 7 });
    fireEvent.pointerMove(window, { clientX: point.x, clientY: point.y, pointerId: 7 });
    fireEvent.pointerUp(window, { clientX: row.terminalPoint.x, clientY: row.terminalPoint.y, pointerId: 7 });
    await settle();
    expect(actions.map(({ action }) => action)).toEqual(row.expectedActions);
    expect(actions[0]?.args).toEqual({
      surfaceId: cataloguePointerTransfer.surface.id,
      x: point.x - cataloguePointerTransfer.surface.left,
      y: point.y - cataloguePointerTransfer.surface.top,
      width: cataloguePointerTransfer.surface.width,
      height: cataloguePointerTransfer.surface.height,
      types: row.types,
    });
    expect(actions[2]?.args).toEqual({
      surfaceId: cataloguePointerTransfer.surface.id,
      x: row.terminalPoint.x - cataloguePointerTransfer.surface.left,
      y: row.terminalPoint.y - cataloguePointerTransfer.surface.top,
      width: cataloguePointerTransfer.surface.width,
      height: cataloguePointerTransfer.surface.height,
      dragData: row.rawPayload,
    });
  });

  it.each(catalogueTerminal.cases)("serializes $terminal catalogue cleanup before the terminal raw drop", async row => {
    const leave: { finish?: () => void } = {};
    const starts: string[] = [];
    const { actions, host } = mountedHost(catalogueTerminal.surface, action => {
      starts.push(action.action);
      if (action.action !== "canvasDragLeave") return Promise.resolve();
      return new Promise<void>((resolve, reject) => {
        leave.finish = () => row.leaveOutcome === "reject" ? reject(new Error("fixture cleanup refusal")) : resolve();
      });
    });
    let dataReads = 0;
    const event = new MouseEvent("drop", { bubbles: true, cancelable: true, clientX: row.point.x, clientY: row.point.y });
    Object.defineProperty(event, "dataTransfer", { value: {
      types: row.types,
      getData: (mime: string) => {
        dataReads += 1;
        if (!row.types.includes(mime)) throw new Error("a foreign drop must not read catalogue data");
        return row.rawPayload;
      },
    } });
    host.dispatchEvent(event);
    const isCatalogue = row.types.includes(catalogueTerminal.mime);
    expect(starts).toEqual(isCatalogue ? ["canvasDragLeave"] : []);
    if (isCatalogue) {
      expect(dataReads).toBe(1);
      host.getBoundingClientRect = () => ({ ...bounds, left: 500, top: 500, x: 500, y: 500 } as DOMRect);
      leave.finish?.();
      await settle();
    } else {
      expect(dataReads).toBe(0);
    }
    expect(starts).toEqual(row.expectedActions);
    expect(actions.map(({ action }) => action)).toEqual(row.expectedActions);
    const drop = actions.find(action => action.action === "canvasDrop");
    if (drop) {
      expect(drop.args).toEqual({
        surfaceId: catalogueTerminal.surface.id,
        x: row.point.x,
        y: row.point.y,
        width: catalogueTerminal.surface.width,
        height: catalogueTerminal.surface.height,
        dragData: row.rawPayload,
      });
    }
  });

  it("sends both quick presses and only then the double click, so no drawing press is swallowed", async () => {
    const { actions, canvas } = mountedHost();
    for (const at of [{ clientX: 40, clientY: 40 }, { clientX: 41, clientY: 40 }]) {
      fireEvent.pointerDown(canvas, { pointerId: 1, button: 0, ...at });
      fireEvent.pointerUp(canvas, { pointerId: 1, button: 0, ...at });
    }
    fireEvent.doubleClick(canvas, { clientX: 41, clientY: 40 });
    await vi.waitFor(() => expect(actions.at(-1)?.action).toBe("canvasDoubleClick"));
    expect(actions.map(({ action }) => action)).toEqual(["canvasPointerDown", "canvasPointerUp", "canvasPointerDown", "canvasPointerUp", "canvasDoubleClick"]);
  });

  it("ignores a release that no press on the canvas started", async () => {
    const { actions, canvas } = mountedHost();
    fireEvent.pointerUp(canvas, { pointerId: 1, button: 0, clientX: 30, clientY: 30 });
    fireEvent.pointerDown(canvas, { pointerId: 1, button: 0, clientX: 40, clientY: 40 });
    fireEvent.pointerUp(canvas, { pointerId: 1, button: 0, clientX: 45, clientY: 45 });
    fireEvent.pointerUp(canvas, { pointerId: 1, button: 0, clientX: 50, clientY: 50 });
    await vi.waitFor(() => expect(actions.at(-1)?.action).toBe("canvasPointerUp"));
    expect(actions.map(({ action, args }) => [action, (args as { x: number }).x])).toEqual([["canvasPointerDown", 40], ["canvasPointerUp", 45]]);
  });

  it("publishes the installed canvas session's double-click contract", () => {
    const { actions, canvas } = mountedHost();
    fireEvent.doubleClick(canvas, { clientX: fixture.doubleClick.x, clientY: fixture.doubleClick.y });
    expect(actions).toEqual([
      {
        controllerId: fixture.surface.controllerId,
        action: "canvasDoubleClick",
        args: {
          surfaceId: fixture.surface.id,
          x: fixture.doubleClick.x,
          y: fixture.doubleClick.y,
          width: fixture.surface.width,
          height: fixture.surface.height,
        },
      },
    ]);
  });


it("validates the neutral camera origin law independently", () => {
  const valid = new Ajv2020().compile({ type: "object", required: ["initial", "wheel", "revision", "activityCases"], additionalProperties: false, properties: { initial: { const: "tick" }, wheel: { const: "gesture" }, revision: { const: "tick" }, activityCases: { type: "array", items: { type: "object", required: ["name", "allowed", "publications"], additionalProperties: false, properties: { name: { type: "string" }, allowed: { type: "boolean" }, publications: { type: "integer", minimum: 0 } } } } } });
  expect(valid(cameraProvenance)).toBe(true);
});

it("keeps camera publication within the mounted window's declared view actions", () => {
  const validate = new Ajv2020().compile({ type: "array", items: { type: "object", required: ["name", "own", "other", "app", "allowed"], additionalProperties: false, properties: { name: { type: "string" }, own: { type: "array" }, other: { type: "array" }, app: { type: "array" }, allowed: { type: "boolean" } } } });
  expect(validate(cameraOwnership)).toBe(true);
  for (const row of cameraOwnership) {
    const own = { id: "pdf.page", actions: row.own }, other = { id: "other", actions: row.other };
    expect(allowsCanvas2dCameraSync({ windowKinds: [own, other], actions: row.app } as never, own as never), row.name).toBe(row.allowed);
  }
});

it("flushes a pending camera and waits for its published pose", async () => {
  vi.useFakeTimers();
  try {
    const actions: HostAction[] = [];
    const host = (x: number, y: number, zoom: number) => createElement(CameraPublicationScopeContext.Provider, { value: "camera-test" }, createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "camera-test", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: x, cameraY: y, zoom, layersJson: "[]" } },
      onAction: (action: HostAction) => { actions.push(action); return Promise.resolve({ kind: "applied", commit: { revision: "1" } }); },
    } as never));
    const view = render(host(0, 0, 1));
    const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    let completed = false;
    const barrier = awaitCameraPublication("camera-test").then(() => { completed = true; });
    await Promise.resolve();
    expect(actions.filter(action => action.action === "setCamera")).toHaveLength(1);
    expect(completed).toBe(false);
    const camera = actions[0]!.args!.camera as { x: number; y: number; zoom: number };
    view.rerender(host(camera.x, camera.y, camera.zoom));
    await barrier;
    expect(completed).toBe(true);
    view.unmount();
  } finally { cleanup(); vi.useRealTimers(); }
});
it("releases a camera barrier on refusal, no-op and unmount", async () => {
  vi.useFakeTimers();
  try {
    const host = (key: string, onAction: () => Promise<unknown>) => createElement(CameraPublicationScopeContext.Provider, { value: key }, createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: key, controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]" } }, onAction,
    } as never));
    const view = render(host("refused", () => Promise.resolve({ kind: "refused" })));
    let canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    await awaitCameraPublication("refused");
    view.rerender(host("noop", () => Promise.resolve({ kind: "applied" })));
    canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    await awaitCameraPublication("noop");
    view.rerender(host("unmount", () => new Promise(() => {})));
    canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    const pending = awaitCameraPublication("unmount");
    view.unmount();
    await pending;
  } finally { cleanup(); vi.useRealTimers(); }
});
it("does not queue an undeclared camera and accepts later authored views, including after an owner switch", async () => {
  vi.useFakeTimers();
  try {
    const law = framingFixture.cases.find(item => item.name === "point")!, actions: HostAction[] = [];
    const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
    const host = (allowed: boolean, x: number, zoom: number, framed: boolean) => createElement(Canvas2dCameraSyncContext.Provider, { value: allowed }, createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "camera-owner", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: x, cameraY: 0, zoom, layersJson: "[]", ...(framed ? { framing: { ...law.request, revision: 1 } } : {}) } }, onAction,
    } as never));
    const view = render(host(false, 0, 8, true));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions).toEqual([]);
    const session = canvasInputSessions().at(-1);
    expect(session.camera).toEqual({ x: law.expected![0], y: law.expected![1], zoom: law.expected![2] });
    view.rerender(host(false, 0, 8, false));
    expect(session.camera).toEqual({ x: 0, y: 0, zoom: 8 });
    view.rerender(host(false, 55, 2, false));
    expect(session.camera).toEqual({ x: 55, y: 0, zoom: 2 });
    const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions).toEqual([]);
    view.rerender(host(true, 55, 2, false));
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions.filter(action => action.action === "setCamera")).toHaveLength(1);
    view.rerender(host(false, 77, 3, false));
    expect(session.camera).toEqual({ x: 77, y: 0, zoom: 3 });
    view.rerender(host(false, 99, 4, false));
    expect(session.camera).toEqual({ x: 99, y: 0, zoom: 4 });
    view.rerender(host(true, 99, 4, false));
    canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, clientX: 50, clientY: 50, deltaY: -1 }));
    view.rerender(host(false, 101, 5, false));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions.filter(action => action.action === "setCamera")).toHaveLength(1);
    expect(session.camera).toEqual({ x: 101, y: 0, zoom: 5 });
    view.unmount();
  } finally { cleanup(); vi.useRealTimers(); }
});

it("publishes initial framing once and keeps navigation through same-window refreshes", async () => {
  vi.useFakeTimers();
  try {
    const law = framingFixture.cases.find(item => item.name === "point")!;
    const actions: HostAction[] = [];
    const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
    const host = (revision: number) => createElement(Canvas2dHost, {
      node: { type: "componentScene",surfaceId: "framed-canvas",controllerId: "framed-owner",componentKind: "canvas-2d",
        canvas2d: { cameraX: 0,cameraY: 0,zoom: 8,layersJson: "[]",framing: { ...law.request,revision } } },
      onAction,
    } as never);
    const view = render(host(1));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions.at(-1)?.args?.camera).toEqual({ x: law.expected![0],y: law.expected![1],zoom: law.expected![2] });
    expect((actions.at(-1) as HostAction & { provenance?: { origin: string } }).provenance?.origin).toBe(cameraProvenance.initial);
    const canvas = view.container.querySelector('[data-testid="canvas-input"]') as HTMLCanvasElement;
    canvas.getBoundingClientRect = () => bounds;
    canvas.dispatchEvent(new WheelEvent("wheel",{ bubbles: true,clientX: 50,clientY: 50,deltaY: -1 }));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect((actions.at(-1) as HostAction & { provenance?: { origin: string } }).provenance?.origin).toBe(cameraProvenance.wheel);
    const navigated = actions.at(-1)?.args?.camera;
    const count = actions.length;
    view.rerender(host(1));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions).toHaveLength(count);
    expect(actions.at(-1)?.args?.camera).toEqual(navigated);
    view.rerender(host(2));
    await vi.advanceTimersByTimeAsync(CAMERA_SYNC_DEBOUNCE_MS);
    expect(actions).toHaveLength(count+1);
    expect(actions.at(-1)?.args?.camera).toEqual({ x: law.expected![0],y: law.expected![1],zoom: law.expected![2] });
    expect((actions.at(-1) as HostAction & { provenance?: { origin: string } }).provenance?.origin).toBe(cameraProvenance.revision);
    view.unmount();
  } finally {
    cleanup();
    vi.useRealTimers();
  }
});

});

it("follows a resized canvas but never moves the view because window chrome changed", () => {
  const law = framingFixture.cases.find(item => item.name === "point")!;
  let right = 0;
  const published: unknown[] = [];
  const session = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, camera => published.push(camera), undefined, () => ({ ...law.request, bounds: [law.request.bounds[0]!, law.request.bounds[1]!, law.request.bounds[2]!, law.request.bounds[3]!] as const, revision: 1 }), undefined, () => ({ top: 0, right, bottom: 0, left: 0 }));
  session.setSize(400, 300, 1);
  expect(published).toHaveLength(1);
  right = 100;
  session.setSize(400, 300, 1);
  expect(published).toHaveLength(1);
  session.setSize(600, 300, 1);
  expect(published).toHaveLength(2);
});

describe("an opened drawing", () => {
  const artboard = { id: "artboard:frame", role: "overlay", framing: true, transform: [1, 0, 0, 1, 0, 0], segments: [{ kind: "move", to: [0, 0] }, { kind: "line", to: [200, 100] }] };
  const measurement = { id: "overlay:measure", role: "overlay", segments: [{ kind: "move", to: [-1000000, -1000000] }, { kind: "line", to: [1000000, 1000000] }] };
  const shown = (document: string, x?: number) => JSON.stringify([{ id: "meta:utility", role: "meta", document }, artboard, measurement, ...(x === undefined ? [] : [{ id: "layer", x, y: 0, width: 100, height: 100 }])]);
  const canvas = (key: string, initial: string, framing?: () => Canvas2dFraming) => {
    const state = { layers: initial };
    const published: { x: number }[] = [];
    const session = new JsonLayersCanvasSession(() => state.layers, { x: 0, y: 0, zoom: 1 }, camera => published.push(camera), undefined, framing);
    session.followDrawings(key);
    session.setSize(400, 300, 1);
    const receive = (layers: string) => {
      state.layers = layers;
      session.syncLayersJson();
    };
    return { published, session, receive };
  };

  it("is framed when its layers arrive, however late", () => {
    vi.useFakeTimers();
    const view = canvas("late", shown("1:first", 900));
    view.session.wheel(0, 0, -200);
    view.published.length = 0;
    vi.advanceTimersByTime(5000);
    view.receive(shown("1:first", 900));
    expect(view.published).toHaveLength(0);
    view.receive(shown("2:second", 300));
    expect(view.published.map(camera => camera.x)).toEqual([200]);
    view.receive(shown("2:second", 2000));
    expect(view.published).toHaveLength(1);
    vi.useRealTimers();
  });

  it("is framed on its artboard alone when it is empty, and although it looks like the one that was left", () => {
    const view = canvas("empty", shown("1:empty"));
    view.session.wheel(0, 0, -200);
    view.published.length = 0;
    view.receive(shown("2:empty"));
    expect(view.published.map(camera => camera.x)).toEqual([100]);
  });

  it("keeps the view while the same drawing is shown, whatever changes in it", () => {
    const view = canvas("kept", shown("1:first", 0));
    view.session.wheel(0, 0, -200);
    view.published.length = 0;
    view.receive(shown("1:first", 2000));
    view.receive(shown("1:first"));
    expect(view.published).toHaveLength(0);
  });

  it("is framed once in a window mounted anew, as after open file, the library and a take-over", () => {
    canvas("remounted", shown("1:first", 0));
    const view = canvas("remounted", shown("2:second", 1000));
    expect(view.published.map(camera => camera.x)).toEqual([550]);
    view.receive(shown("2:second", 2000));
    expect(view.published).toHaveLength(1);
  });

  it("is framed once at the first start of a stored drawing, by the program's framing alone", () => {
    const view = canvas("first-start", shown("1:stored", 0), () => ({ revision: 1, bounds: [0, 0, 200, 100], padding: 48 }));
    view.receive(shown("1:stored", 2000));
    expect(view.published.map(camera => camera.x)).toEqual([100]);
  });
});


it("publishes document activity cameras only through the mounted window's declared owner", () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  for (const row of cameraProvenance.activityCases) {
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
    const activity = documentActivityForRootV1(scope.rootRef);
    const actions: HostAction[] = [];
    const onAction = (action: HostAction) => { actions.push(action); return Promise.resolve(); };
    const host = createElement(Canvas2dCameraSyncContext.Provider, { value: row.allowed }, createElement(Canvas2dHost, {
      node: { type: "componentScene", surfaceId: "activity-canvas", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: "[]" } }, onAction,
    } as never));
    const view = render(createElement(ShellScopeProvider, { scope, children: host }));
    expect(activity.cameraThereV1(activity.currentSignsV1()), row.name).toBe(row.allowed);
    activity.askCameraV1();
    const switching = activity.documentSwitchesV1.begin("example");
    switching.end();
    expect(actions.filter(action => action.action === "setCamera"), row.name).toHaveLength(row.publications);
    view.unmount();
    expect(activity.cameraThereV1(activity.currentSignsV1()), row.name).toBe(false);
    activity.askCameraV1();
    expect(actions.filter(action => action.action === "setCamera"), row.name).toHaveLength(row.publications);
  }
  vi.unstubAllGlobals();
});
