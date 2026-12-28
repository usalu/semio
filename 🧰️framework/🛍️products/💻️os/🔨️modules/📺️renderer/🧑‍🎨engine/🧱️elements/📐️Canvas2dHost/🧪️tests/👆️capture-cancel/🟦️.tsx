import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./🔣️.json";

it("ignores a prior pointer's delayed capture loss while a new drawing is active", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const bounds = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON: () => ({}) } as DOMRect);
  const context = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as never);
  const properties = ["setPointerCapture", "hasPointerCapture", "releasePointerCapture"] as const;
  const old = properties.map(key => Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, key));
  Object.defineProperties(HTMLCanvasElement.prototype, { setPointerCapture: { configurable: true, value: () => {} }, hasPointerCapture: { configurable: true, value: () => true }, releasePointerCapture: { configurable: true, value: () => {} } });
  const actions: { action: string; args: Record<string, unknown> }[] = [];
  const session = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, () => {}, (action, args) => { actions.push({ action, args: args ?? {} }); });
  vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const container = document.createElement("div"); document.body.appendChild(container); const root = createRoot(container);
  try {
    await act(async () => { root.render(createElement(WasmCanvas, { sessionFactory: () => session })); });
    const canvas = container.querySelector("canvas")!;
    const send = async (type: string, pointerId: number) => {
      const event = new MouseEvent(type, { bubbles: true, clientX: fixture.x, clientY: fixture.y, button: 0 }); Object.defineProperty(event, "pointerId", { value: pointerId });
      await act(async () => { canvas.dispatchEvent(event); });
    };
    await send("pointerdown", fixture.firstPointer); await send("pointerup", fixture.firstPointer);
    await send("pointerdown", fixture.nextPointer); await send("lostpointercapture", fixture.firstPointer);
    expect(actions.map(row => row.action)).toEqual(["canvasPointerDown", "canvasPointerUp", "canvasPointerDown"]);
    await send("lostpointercapture", fixture.nextPointer);
    expect(actions.at(-1)).toMatchObject({ action: "canvasPointerUp", args: { cancelled: true } });
    await send("pointerup", fixture.nextPointer); await send("pointerdown", fixture.thirdPointer);
    expect(actions.map(row => row.action)).toEqual(["canvasPointerDown", "canvasPointerUp", "canvasPointerDown", "canvasPointerUp", "canvasPointerDown"]);
    await send("pointerleave", fixture.thirdPointer);
    expect(actions.at(-1)!.action).toBe("canvasPointerDown");
    await send("pointerup", fixture.thirdPointer); await send("pointerdown", fixture.fourthPointer);
    expect(actions.slice(-2)).toMatchObject([{ action: "canvasPointerUp" }, { action: "canvasPointerDown" }]);
    expect(actions.at(-2)!.args.cancelled).not.toBe(true);
    await send("pointerdown", fixture.fifthPointer);
    expect(actions.at(-1)).toMatchObject({ action: "canvasPointerUp", args: { cancelled: true } });
    const count = actions.length;
    await send("pointerup", fixture.fourthPointer); await send("pointerup", fixture.fifthPointer);
    expect(actions).toHaveLength(count);
    await send("pointerdown", fixture.sixthPointer); expect(actions.at(-1)!.action).toBe("canvasPointerDown");
  } finally {
    await act(async () => root.unmount()); container.remove(); bounds.mockRestore(); context.mockRestore();
    properties.forEach((key, index) => { const descriptor = old[index]; if (descriptor) Object.defineProperty(HTMLCanvasElement.prototype, key, descriptor); else delete (HTMLCanvasElement.prototype as any)[key]; }); vi.unstubAllGlobals();
  }
});
