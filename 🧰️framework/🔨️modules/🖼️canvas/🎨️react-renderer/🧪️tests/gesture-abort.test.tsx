import { cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { WasmCanvas } from "../🟦️.tsx";

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("ends a running gesture when the window loses focus and ignores a palm beside the pen", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const event = (type: string, pointerId: number, pointerType = "mouse", buttons = 1) => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId, pointerType, buttons, clientX: 20, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", 1);
  window.dispatchEvent(new Event("blur"));
  event("pointerup", 1);
  expect(session.pointerCancel.mock.calls.map((call) => call.at(-1))).toEqual([1]);
  expect(session.pointerUp).not.toHaveBeenCalled();
  event("pointermove", 1, "mouse", 0);
  expect(session.pointerMove).toHaveBeenCalledTimes(1);
  event("pointerdown", 2, "pen");
  event("pointerdown", 3, "touch");
  event("pointerup", 3, "touch");
  event("pointerup", 2, "pen");
  expect(session.pointerDown.mock.calls.map((call) => call.at(-1))).toEqual([1, 2]);
  expect(session.pointerUp.mock.calls.map((call) => call.at(-1))).toEqual([2]);
});

it("tells a gesture the system takes away from one a second finger ends", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn(), pointerInterrupted: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const event = (type: string, pointerId: number, pointerType = "mouse") => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId, pointerType, buttons: 1, clientX: 20 + pointerId, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", 1);
  event("pointercancel", 1);
  expect([session.pointerInterrupted.mock.calls.length, session.pointerCancel.mock.calls.length]).toEqual([1, 0]);
  event("pointerdown", 2, "touch");
  event("pointerdown", 3, "touch");
  expect([session.pointerInterrupted.mock.calls.length, session.pointerCancel.mock.calls.length]).toEqual([1, 1]);
});
