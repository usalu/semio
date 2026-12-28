import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./🔣️.json";

it("mounts the real canvas pointer path before an image finishes decoding", async () => {
  let finish!: () => void;
  const decoding = new Promise<void>(resolve => { finish = resolve; });
  const decode = vi.fn(() => decoding);
  vi.stubGlobal("Image", function () { return Object.assign(document.createElement("img"), { decode }); });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const bounds = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: fixture.width, bottom: fixture.height, width: fixture.width, height: fixture.height, toJSON: () => ({}) } as DOMRect);
  const context = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as never);
  const capture = vi.fn(); Object.defineProperty(HTMLCanvasElement.prototype, "setPointerCapture", { configurable: true, value: capture });
  const actions: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ kind: "image", dataUrl: fixture.image }]), { x: 0, y: 0, zoom: 1 }, () => {}, action => { actions.push(action); });
  const paint = vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const container = document.createElement("div"); document.body.appendChild(container);
  const root = createRoot(container);
  try {
    await act(async () => { root.render(createElement(WasmCanvas, { sessionFactory: () => session })); });
    const canvas = container.querySelector("canvas")!;
    const event = new MouseEvent("pointerdown", { bubbles: true, clientX: fixture.press[0], clientY: fixture.press[1], button: 0 });
    Object.defineProperty(event, "pointerId", { value: 1 });
    await act(async () => { canvas.dispatchEvent(event); });
    expect(decode).toHaveBeenCalledOnce();
    expect(actions).toContain("canvasPointerDown");
    expect(capture).toHaveBeenCalledWith(1);
    expect(paint).toHaveBeenCalled();
    finish(); await vi.waitFor(() => expect(paint.mock.calls.length).toBeGreaterThanOrEqual(2));
  } finally {
    finish(); await act(async () => root.unmount()); container.remove();
    bounds.mockRestore(); context.mockRestore(); delete (HTMLCanvasElement.prototype as any).setPointerCapture; vi.unstubAllGlobals();
  }
});
