/** 👆️ On a touch screen one finger draws, two fingers move the camera and a held finger opens the context menu, without stray presses. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { WasmCanvas, type WasmCanvasSession } from "@semio-tech/framework/canvas/react-renderer";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { attachTouchContextMenuV1 } from "../../../👆️long-press/🟦️.ts";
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
  vi.useRealTimers();
  vi.unstubAllGlobals();
  if (rect) Object.defineProperty(HTMLElement.prototype, "getBoundingClientRect", rect);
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
