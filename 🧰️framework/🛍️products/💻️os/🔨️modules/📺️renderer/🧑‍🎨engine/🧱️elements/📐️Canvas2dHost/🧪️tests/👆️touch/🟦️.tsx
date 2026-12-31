/** 👆️ On a touch screen one finger draws, two fingers move the camera and a held finger opens the context menu, without stray presses. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { WasmCanvas, type WasmCanvasSession } from "@semio-tech/framework/canvas/react-renderer";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { attachTouchContextMenuV1 } from "../../../👆️long-press/🟦️.ts";
import owners from "../../../⌨️editor-input/🧪️tests/🧫️fixtures/viewport-owner.json";
import { actionSemanticsForKind, createMemoryStoragePort, type ActionDescriptor, type ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createVersionedRegisterV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { inputBarrierForRootV1 } from "../../../🚦️input-order/🟦️.ts";
import { windowInputReadersV1 } from "../../../🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { beginActiveInput, WindowActiveUtilityContext, WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useSceneState } from "../../🔶️scene/🟦️.tsx";
import { Canvas2dHost } from "../../🟦️.tsx";
import chartFixture from "../../../../../../🔌️plugin/🪟️window-kits/📈️chart/🎯️readout/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import lateScene from "../🧫️fixtures/canvas-late-scene.json";
import viewportFixture from "../🧫️fixtures/canvas-viewport-publication.json";
import { useCanvasViewportPublication } from "../../📏️viewport-publication/🟦️.ts";
import type { ShellInputActionV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { Canvas2dWindowInputContext, resolveCanvas2dWindowInput } from "../../📷️camera-owner/🟦️.ts";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { canvasGestureFlagsV1 } from "../../🧭️navigation/🟦️.ts";
import { canvasKeyboardCursorRecordV1 } from "../../🎯️keyboard-cursor/🟦️.tsx";
import cases from "../🧫️fixtures/window-utility.json";
import fixture from "../🧫️fixtures/👆️touch.json";
import controlTouches from "../🧫️fixtures/longpress-control.json";

const rect = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "getBoundingClientRect");

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  HTMLElement.prototype.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 400, bottom: 300, width: 400, height: 300, toJSON: () => ({}) }) as DOMRect;
  Object.assign(HTMLCanvasElement.prototype, { setPointerCapture: () => {}, releasePointerCapture: () => {}, hasPointerCapture: () => false });
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  if (rect) Object.defineProperty(HTMLElement.prototype, "getBoundingClientRect", rect);
});

it.each(cases)("routes $scene to $choice before a new picture arrives", async ({ scene, localDrag, choice, cameraX, selected }) => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const cell = createVersionedRegisterV1<string | null>(scene);
  const readers = windowInputReadersV1(cell, createVersionedRegisterV1<string | null>(null));
  const owner = { surfaceId: "plan", utilityId: scene, read: readers.readWindowUtility, readTool: readers.readTool };
  const layersJson = JSON.stringify([{ role: "meta", utility: scene, localDrag, selectionIds: ["a"], keyboardCursor: { mode: "click" } }]);
  const node = { surfaceId: "plan", controllerId: "editor", canvas2d: { layersJson } };
  const onAction = vi.fn();
  let state!: ReturnType<typeof useSceneState>;
  function View() {
    state = useSceneState({ node: node as Parameters<typeof useSceneState>[0]["node"], onAction });
    return <div ref={state.containerRef} data-surface-id="plan"><WasmCanvas sessionFactory={state.sessionFactory} /></div>;
  }
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const { container } = render(<ShellScopeProvider scope={scope}><WindowActiveUtilityContext.Provider value={owner}><View /></WindowActiveUtilityContext.Provider></ShellScopeProvider>);
  await act(async () => {});
  const canvas = container.querySelector("canvas")!;
  vi.spyOn(canvas, "setPointerCapture").mockImplementation(() => { throw new DOMException("Released pointer", "NotFoundError"); });
  const end = beginActiveInput(cell);
  let resolve!: (outcome: { kind: string }) => void;
  const command = new Promise<{ kind: string }>(done => { resolve = done; });
  inputBarrierForRootV1(scope.rootRef).track("setActiveUtility", "user", command);
  act(() => {
    for (const type of ["pointerdown", "pointermove", "pointerup"]) canvas.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 7, pointerType: "mouse", buttons: type === "pointerup" ? 0 : 1, clientX: type === "pointerdown" ? 20 : 60, clientY: 20 }));
  });
  expect(state.cameraRef.current.x).toBe(0);
  expect(onAction).not.toHaveBeenCalled();
  await act(async () => { cell.write(choice, null); end(); resolve({ kind: "applied" }); await command; });
  await act(async () => { await vi.advanceTimersByTimeAsync(40); });
  expect(state.cameraRef.current.x).toBe(cameraX);
  expect(onAction.mock.calls.some(([event]) => event.action === "canvasPointerDown")).toBe(cameraX === 0);
  const utility = state.readUtility();
  expect(utility).toBe(choice ?? "select");
  expect(canvasGestureFlagsV1(layersJson, utility).selected).toBe(selected);
  expect(canvasKeyboardCursorRecordV1(layersJson, utility)).toBeNull();
  expect(canvasKeyboardCursorRecordV1(layersJson, scene)?.utility).toBe(scene);
});

for (const row of fixture) it(row.id, async () => {
  const calls: string[] = [];
  const at = (name: string) => (x: number, y: number) => void calls.push(`${name} ${x},${y}`);
  const session: WasmCanvasSession = { attachCanvas: async () => {}, setSize: () => {}, renderFrame: () => {}, pointerDown: at("down"), pointerMove: at("move"), pointerUp: at("up"), doubleClick: at("double"), pointerCancel: () => void (calls.at(-1) === "cancel" || calls.push("cancel")), pinch: () => void (calls.at(-1) === "pinch" || calls.push("pinch")) };
  const factory = () => session;
  const { container } = render(<WasmCanvas sessionFactory={factory} />);
  await act(async () => {});
  const canvas = container.querySelector("canvas")!;
  container.addEventListener("contextmenu", (event) => at("menu")(event.clientX, event.clientY));
  const detach = attachTouchContextMenuV1(container, { holdMs: 500, slopPx: 10 });
  const fire = (type: string, pointerId: number, clientX: number, clientY: number) => {
    const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX, clientY });
    Object.defineProperties(event, { pointerId: { value: pointerId }, pointerType: { value: "touch" } });
    act(() => void canvas.dispatchEvent(event));
  };
  for (const [step, id, x, y] of row.steps as [string, number, number, number][]) {
    if (step === "wait") act(() => void vi.advanceTimersByTime(id));
    else fire(step === "menu" ? "contextmenu" : step === "dblclick" ? step : `pointer${step}`, id, x, y);
  }
  detach();
  expect(calls).toEqual(row.calls);
});

it("ends a mouse gesture once, where the button went up, also over a panel, and ignores what no press on the canvas started", async () => {
  const calls: string[] = [];
  const at = (name: string) => (x: number, y: number) => void calls.push(`${name} ${x},${y}`);
  const session: WasmCanvasSession = { attachCanvas: async () => {}, setSize: () => {}, renderFrame: () => {}, pointerDown: at("down"), pointerMove: at("move"), pointerUp: at("up"), pointerCancel: () => void calls.push("cancel") };
  const factory = () => session;
  const { container } = render(<WasmCanvas sessionFactory={factory} />);
  await act(async () => {});
  const canvas = container.querySelector("canvas")!;
  const panel = document.body.appendChild(document.createElement("aside"));
  const fire = (target: Element, type: string, buttons: number, clientX: number) => {
    const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX, clientY: 20, buttons });
    Object.defineProperties(event, { pointerId: { value: 1 }, pointerType: { value: "mouse" } });
    act(() => void target.dispatchEvent(event));
  };
  fire(canvas, "pointerup", 0, 10);
  fire(canvas, "pointermove", 1, 11);
  fire(canvas, "pointerdown", 1, 40);
  fire(canvas, "pointerleave", 1, 390);
  fire(panel, "pointerup", 0, 500);
  fire(panel, "pointerdown", 1, 510);
  fire(panel, "pointerup", 0, 520);
  fire(canvas, "pointerup", 0, 50);
  expect(calls).toEqual(["down 40,20", "up 500,20"]);
  panel.remove();
});

it.each(owners.destinations)("preserves touch menu ownership across $change changes", ({ change, deliver }) => {
  const view = render(<div data-slot="window" data-surface-window-id="original"><div data-surface-id="original"><canvas /></div></div>);
  const canvas = view.container.querySelector("canvas")!;
  const surface = canvas.parentElement!;
  const owner = change.startsWith("surface-") && change !== "surface-id" ? surface.parentElement! : surface;
  const held = vi.fn(), menu = vi.fn();
  const detach = attachTouchContextMenuV1(surface, { holdMs: 500, slopPx: 10, held });
  surface.addEventListener("contextmenu", menu);
  canvas.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch", pointerId: 1 }));
  if (change === "canvas") canvas.replaceWith(document.createElement("canvas"));
  else owner.setAttribute("data-" + change, "other");
  vi.advanceTimersByTime(510);
  surface.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
  detach();
  expect(held).toHaveBeenCalledTimes(deliver ? 1 : 0);
  expect(menu).toHaveBeenCalledTimes(deliver ? 1 : 0);
});

it.each(owners.controls)("keeps long press on a nested %s out of the viewport", role => {
  const { container } = render(<div role={role}><span /></div>);
  const held = vi.fn();
  const detach = attachTouchContextMenuV1(container, { holdMs: 500, slopPx: 10, held });
  container.querySelector("span")!.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch", pointerId: 1 }));
  vi.advanceTimersByTime(510);
  detach();
  expect(held).not.toHaveBeenCalled();
});

it("stops a long press if handing off the gesture cancels the pointer", () => {
  const { container } = render(<canvas />);
  const canvas = container.querySelector("canvas")!;
  const fire = (type: string) => canvas.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerType: "touch", pointerId: 1 }));
  const claim = vi.fn(() => false);
  const detach = attachTouchContextMenuV1(container, { holdMs: 500, slopPx: 10, held: () => fire("pointercancel"), claim });
  fire("pointerdown");
  vi.advanceTimersByTime(510);
  detach();
  expect(claim).not.toHaveBeenCalled();
});

it.each(controlTouches)("disarms canvas long press for $id", ({ first, second, menus }) => {
  const { container } = render(<div data-slot="window" data-surface-window-id="original"><div data-surface-id="original"><canvas /><div data-gesture-bar><button>Done</button></div></div></div>);
  const surface = container.querySelector<HTMLElement>("[data-surface-id]")!;
  const held = vi.fn(), menu = vi.fn();
  surface.addEventListener("contextmenu", menu);
  const detach = attachTouchContextMenuV1(surface, { holdMs: 500, slopPx: 10, held });
  const down = (selector: string, pointerId: number) => container.querySelector(selector)!.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch", pointerId }));
  const db = new DatabaseSync(":memory:");
  db.exec("CREATE TABLE touches (id INTEGER PRIMARY KEY)");
  db.exec("INSERT INTO touches VALUES (1), (2)");
  expect(db.prepare("SELECT CASE WHEN COUNT(*) = 1 THEN 1 ELSE 0 END AS menus FROM touches").get()?.menus).toBe(menus);
  db.close();
  down(first, 1);
  down(second, 2);
  vi.advanceTimersByTime(510);
  expect(held).toHaveBeenCalledTimes(menus);
  expect(menu).toHaveBeenCalledTimes(menus);
  detach();
});

it("preserves a native context menu on a touched gesture control", () => {
  const { container } = render(<div data-gesture-bar><button>Done</button></div>);
  const button = container.querySelector("button")!;
  const detach = attachTouchContextMenuV1(container, { holdMs: 500, slopPx: 10 });
  button.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "touch", pointerId: 1 }));
  const menu = new MouseEvent("contextmenu", { bubbles: true, cancelable: true });
  expect(button.dispatchEvent(menu)).toBe(true);
  detach();
});

it("connects the navigator and touch menu when the Draw scene arrives after the host", async () => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: lateScene.locale });
  const sceneNode = (ready: boolean) => ({
    ...lateScene.node,
    ...(ready ? { canvas2d: { layersJson: JSON.stringify(lateScene.layers) } } : {}),
  }) as Parameters<typeof Canvas2dHost>[0]["node"];
  const view = (ready: boolean) => <ShellScopeProvider scope={scope}><Canvas2dHost node={sceneNode(ready)} onAction={() => {}} /></ShellScopeProvider>;
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const mounted = render(view(false));
  expect(mounted.container.querySelector("canvas")).toBeNull();
  mounted.rerender(view(true));
  await act(async () => {});
  expect(Boolean(mounted.container.querySelector('[data-slot="canvas-navigator"]'))).toBe(lateScene.expected.navigator);

  const menus = vi.fn();
  mounted.container.addEventListener("contextmenu", menus);
  const fireDown = () => {
    const { pointerId, x, y } = lateScene.input;
    const event = new MouseEvent("pointerdown", { bubbles: true, cancelable: true, clientX: x, clientY: y });
    Object.defineProperties(event, { pointerId: { value: pointerId }, pointerType: { value: "touch" } });
    act(() => void mounted.container.querySelector("canvas")!.dispatchEvent(event));
  };
  fireDown();
  await act(async () => { await vi.advanceTimersByTimeAsync(lateScene.input.holdMs); });
  expect(menus).toHaveBeenCalledTimes(lateScene.expected.menus);

  mounted.rerender(view(false));
  mounted.rerender(view(true));
  await act(async () => {});
  fireDown();
  mounted.rerender(view(false));
  await act(async () => { await vi.advanceTimersByTimeAsync(lateScene.input.holdMs); });
  expect(menus).toHaveBeenCalledTimes(lateScene.expected.menus);
});

it("reports the mounted viewport through its exact pane and republishes after document replacement", async () => {
  const { locale, pluginId, appId, sessionInstanceId, windowId, controllerId, surfaceId, dimensions, attachments } = viewportFixture;
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale });
  const owners = new LocalDocumentOwnerRegistryV1();
  const [first, replacement] = attachments.map(attachment => owners.acquire({ pluginId, appId, sessionInstanceId, ...attachment }));
  let settleFirst!: (result: { kind: string }) => void;
  const firstPublication = new Promise<{ kind: string }>(resolve => { settleFirst = resolve; });
  const onAction = vi.fn(async (_action: ActionDescriptor, _lifecycle?: ActionDispatchLifecycleV1) => ({ kind: "applied" }))
    .mockImplementationOnce(() => firstPublication);
  const node = { surfaceId, controllerId, canvas2d: { layersJson: "[]" } } as Parameters<typeof Canvas2dHost>[0]["node"];
  const kind = { id: surfaceId, actions: [] };
  const actions = (allowed: boolean) => {
    const kind = allowed ? "view" as const : "mutation" as const;
    return [{ id: "canvasViewport", kind, label: "Viewport", iconId: "box", semantics: actionSemanticsForKind(kind), inPalette: false, args: [] }];
  };
  const view = (owner: typeof first, allowed = true) => <ShellScopeProvider scope={scope}>
    <WindowInstanceIdContext.Provider value={windowId}>
      <LocalDocumentOwnerContext.Provider value={owner!}>
        <Canvas2dWindowInputContext.Provider value={resolveCanvas2dWindowInput({ windowKinds: [kind], actions: actions(allowed) }, kind)}>
          <Canvas2dHost node={node} onAction={onAction} />
        </Canvas2dWindowInputContext.Provider>
      </LocalDocumentOwnerContext.Provider>
    </WindowInstanceIdContext.Provider>
  </ShellScopeProvider>;
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const mediaQueries = new Map<number, EventTarget>();
  vi.stubGlobal("matchMedia", (query: string) => {
    const target = new EventTarget();
    mediaQueries.set(Number(/([\d.]+)dppx/.exec(query)?.[1]), target);
    return target;
  });
  vi.stubGlobal("devicePixelRatio", dimensions.dpr);
  const mounted = render(view(first));
  await act(async () => {});
  expect(onAction.mock.calls.map(([action]) => action)).toEqual([{
    controllerId, action: "canvasViewport", args: { viewport: dimensions, sequence: 1 },
    provenance: { windowId, causedBy: null, origin: "tick" },
  }]);
  const firstLifecycle = onAction.mock.calls[0]?.[1];
  expect(firstLifecycle?.awaitCompletion).toBe(true);
  expect(firstLifecycle?.isCurrent?.()).toBe(true);

  let previousDpr = dimensions.dpr;
  for (const dpr of viewportFixture.dprUpdates) {
    const mediaQuery = mediaQueries.get(previousDpr)!;
    vi.stubGlobal("devicePixelRatio", dpr);
    act(() => { mediaQuery.dispatchEvent(new Event("change")); });
    previousDpr = dpr;
  }
  expect(onAction).toHaveBeenCalledTimes(1);
  await act(async () => { settleFirst({ kind: "applied" }); await firstPublication; });
  expect(onAction).toHaveBeenCalledTimes(2);
  const measuredViewport = { ...dimensions, dpr: previousDpr };
  expect(onAction.mock.calls[1]?.[0].args).toEqual({ viewport: measuredViewport, sequence: 2 });

  owners.retire(first!.identity);
  expect(firstLifecycle?.isCurrent?.()).toBe(false);
  mounted.rerender(view(replacement));
  await act(async () => {});
  expect(onAction).toHaveBeenCalledTimes(3);
  expect(onAction.mock.calls[2]?.[0].args).toEqual({ viewport: measuredViewport, sequence: 1 });

  mounted.rerender(view(replacement, false));
  await act(async () => {});
  expect(onAction).toHaveBeenCalledTimes(4);
  expect(onAction.mock.calls[3]?.[0].args).toEqual({ viewport: null, sequence: 2 });
});

it("withdraws a hidden pane and orders a quick reopen after its in-flight withdrawal", async () => {
  const { locale, pluginId, appId, sessionInstanceId, windowId, controllerId, surfaceId, dimensions, attachments, lifecycle } = viewportFixture;
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale });
  const owners = new LocalDocumentOwnerRegistryV1();
  const owner = owners.acquire({ pluginId, appId, sessionInstanceId, ...attachments[0]! });
  let settleWithdrawal!: (result: { kind: string }) => void;
  const withdrawal = new Promise<{ kind: string }>(resolve => { settleWithdrawal = resolve; });
  const onAction = vi.fn(async (_action: ActionDescriptor) => ({ kind: "applied" }))
    .mockImplementationOnce(async () => ({ kind: "applied" }))
    .mockImplementationOnce(() => withdrawal);
  const node = { surfaceId, controllerId, canvas2d: { layersJson: "[]" } } as Parameters<typeof Canvas2dHost>[0]["node"];
  const kind = { id: surfaceId, actions: [] };
  const actions = [{ id: "canvasViewport", kind: "view" as const, label: "Viewport", iconId: "box", semantics: actionSemanticsForKind("view"), inPalette: false, args: [] }];
  const view = (shown: boolean) => <ShellScopeProvider scope={scope}>
    <WindowInstanceIdContext.Provider value={windowId}>
      <LocalDocumentOwnerContext.Provider value={owner}>
        <Canvas2dWindowInputContext.Provider value={resolveCanvas2dWindowInput({ windowKinds: [kind], actions }, kind)}>
          {shown ? <Canvas2dHost node={node} onAction={onAction} /> : null}
        </Canvas2dWindowInputContext.Provider>
      </LocalDocumentOwnerContext.Provider>
    </WindowInstanceIdContext.Provider>
  </ShellScopeProvider>;

  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  vi.stubGlobal("devicePixelRatio", dimensions.dpr);
  const mounted = render(view(true));
  await act(async () => {});
  expect(onAction).toHaveBeenCalledTimes(1);

  mounted.rerender(view(false));
  await act(async () => {});
  expect(onAction).toHaveBeenCalledTimes(2);
  expect(onAction.mock.calls[1]?.[0].args).toEqual({ viewport: null, sequence: lifecycle.withdrawalSequence });

  vi.stubGlobal("devicePixelRatio", lifecycle.reopenedDpr);
  mounted.rerender(view(true));
  await act(async () => {});
  expect(onAction).toHaveBeenCalledTimes(2);
  await act(async () => { settleWithdrawal({ kind: "applied" }); await withdrawal; });
  expect(onAction).toHaveBeenCalledTimes(3);
  expect(onAction.mock.calls[2]?.[0].args).toEqual({
    viewport: { ...dimensions, dpr: lifecycle.reopenedDpr }, sequence: lifecycle.reopenedSequence,
  });
  owners.retire(owner.identity);
  mounted.rerender(view(false));
  await act(async () => {});
  expect(onAction).toHaveBeenCalledTimes(3);
});

it("withdraws a zero-size pane without withdrawing its visible sibling", async () => {
  const { pluginId, appId, sessionInstanceId, windowId, controllerId, dimensions, attachments, sibling } = viewportFixture;
  const owners = new LocalDocumentOwnerRegistryV1();
  const owner = owners.acquire({ pluginId, appId, sessionInstanceId, ...attachments[0]! });
  const onAction = vi.fn(async (_action: ActionDescriptor) => ({ kind: "applied" }));
  let right!: ReturnType<typeof useCanvasViewportPublication>;
  let left!: ReturnType<typeof useCanvasViewportPublication>;
  function View() {
    right = useCanvasViewportPublication(windowId, controllerId, true, onAction);
    left = useCanvasViewportPublication(sibling.windowId, controllerId, true, onAction);
    return null;
  }
  render(<LocalDocumentOwnerContext.Provider value={owner}><View /></LocalDocumentOwnerContext.Provider>);
  const visible = { width: dimensions.cssWidth, height: dimensions.cssHeight, dpr: dimensions.dpr };
  await act(async () => { right(visible); left(visible); });
  await act(async () => { right({ ...visible, height: sibling.hiddenHeight }); });
  const [rightOpen, leftOpen, rightHidden] = onAction.mock.calls.map(([action]) => action as ShellInputActionV1);
  expect(rightOpen?.provenance?.windowId).toBe(windowId);
  expect(leftOpen?.provenance?.windowId).toBe(sibling.windowId);
  expect(rightHidden?.provenance?.windowId).toBe(windowId);
  expect(rightHidden?.args).toEqual({ viewport: null, sequence: sibling.hiddenSequence });
  expect(onAction).toHaveBeenCalledTimes(3);
  owners.retire(owner.identity);
});

it("connects a chart touch tap through the mounted canvas host", async () => {
  const view = chartFixture.charts[0]!, inside = chartFixture.pointer[1]!, outside = chartFixture.pointer[3]!;
  const scope = createShellScope({storage: createMemoryStoragePort(), initialLocale: "de"});
  const node = {
    surfaceId: "energy.results.monthly-chart",
    controllerId: "energy.results",
    canvas2d: {layersJson: JSON.stringify(view.records), cameraX: 320, cameraY: 160, zoom: 1},
  } as Parameters<typeof Canvas2dHost>[0]["node"];
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({x: 0, y: 0, left: 0, top: 0, right: 640, bottom: 320, width: 640, height: 320, toJSON() {}} as DOMRect);
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const mounted = render(<ShellScopeProvider scope={scope}><Canvas2dHost node={node} onAction={() => {}} /></ShellScopeProvider>);
  await act(async () => {});
  const canvas = mounted.container.querySelector("canvas")!;
  const send = (type: "pointerdown" | "pointerup", pointerId: number, x: number, y: number) => {
    canvas.dispatchEvent(new PointerEvent(type, {bubbles: true, pointerId, pointerType: "touch", clientX: x, clientY: y, button: 0, buttons: type === "pointerdown" ? 1 : 0}));
  };
  const tip = () => mounted.container.querySelector("[data-chart-readout-tip]");
  const slider = mounted.container.querySelector('[data-chart-readout][role="slider"]')!;
  expect(tip()).toBeNull();
  act(() => {
    send("pointerdown", 1, inside.at[0]!, inside.at[1]!);
    send("pointerup", 1, inside.at[0]!, inside.at[1]!);
  });
  expect(tip()?.textContent).toBe(inside.sentence);
  expect(slider.getAttribute("aria-valuetext")).toBe(inside.sentence);
  act(() => {
    send("pointerdown", 2, outside.at[0]!, outside.at[1]!);
    send("pointerup", 2, outside.at[0]!, outside.at[1]!);
  });
  expect(tip()).toBeNull();
  act(() => {
    send("pointerdown", 3, inside.at[0]! - 40, inside.at[1]!);
    send("pointerup", 3, inside.at[0]!, inside.at[1]!);
  });
  expect(tip()).toBeNull();
});
