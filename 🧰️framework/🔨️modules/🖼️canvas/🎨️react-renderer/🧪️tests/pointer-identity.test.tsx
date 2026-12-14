import { cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./pointer-identity.json" with { type: "json" };
import { WasmCanvas } from "../🟦️.tsx";

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("carries the captured pointer through release and cancellation", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  const captured = new Set<number>();
  canvas.setPointerCapture = (id) => { captured.add(id); };
  canvas.hasPointerCapture = (id) => captured.has(id);
  canvas.releasePointerCapture = (id) => { captured.delete(id); };
  const event = (type: string, pointerId: number) => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId, clientX: 20, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", fixture.down);
  event("pointermove", fixture.foreign);
  event("pointerup", fixture.foreign);
  event("pointermove", fixture.release);
  event("pointerup", fixture.release);
  event("pointerdown", fixture.cancel);
  event("pointercancel", fixture.cancel);
  expect(session.pointerDown.mock.calls.map((call) => call.at(-1))).toEqual([fixture.down, fixture.cancel]);
  expect(session.pointerMove.mock.calls.map((call) => call.at(-1))).toEqual([fixture.release]);
  expect(session.pointerUp.mock.calls.map((call) => call.at(-1))).toEqual([fixture.release]);
  expect(session.pointerCancel.mock.calls.map((call) => call.at(-1))).toEqual([fixture.cancel]);
});
