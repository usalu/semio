/** 👆️ On a touch screen one finger draws, two fingers move the camera and a held finger opens the context menu, without stray presses. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { WasmCanvas, type WasmCanvasSession } from "@semio-tech/framework/canvas/react-renderer";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { attachTouchContextMenuV1 } from "../../../👆️long-press/🟦️.ts";
import owners from "../../../⌨️editor-input/🧪️tests/🧫️fixtures/viewport-owner.json";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createVersionedRegisterV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { inputBarrierForRootV1 } from "../../../🚦️input-order/🟦️.ts";
import { windowInputReadersV1 } from "../../../🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { beginActiveInput, WindowActiveUtilityContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { useSceneState } from "../../🔶️scene/🟦️.tsx";
import { canvasGestureFlagsV1 } from "../../🧭️navigation/🟦️.ts";
import { canvasKeyboardCursorRecordV1 } from "../../🎯️keyboard-cursor/🟦️.tsx";
import cases from "../🧫️fixtures/window-utility.json";
import fixture from "../🧫️fixtures/👆️touch.json";

const rect = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "getBoundingClientRect");

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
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
