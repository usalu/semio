/** 🧪️ Keeps the live band geometry out of the browser's resize delivery cycle. */
import { render } from "@testing-library/react";
import * as React from "react";
import { expect, it, vi } from "vitest";
import { Layout } from "@semio-tech/ui-react";
import { clearance } from "./shell-borders.cases.json";

it("updates the clearance once per frame and retires a queued measurement on unmount", () => {
  let height = clearance.initial;
  const callbacks = new Map<Element, () => void>();
  const frames = new Map<number, FrameRequestCallback>();
  let nextFrame = 0;
  const frame = vi.spyOn(window, "requestAnimationFrame").mockImplementation(callback => {
    frames.set(++nextFrame, callback);
    return nextFrame;
  });
  const cancel = vi.spyOn(window, "cancelAnimationFrame").mockImplementation(handle => { frames.delete(handle); });
  const measure = vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockImplementation(function (this: HTMLElement) {
    return this.dataset.layoutBand === "start" ? height : 0;
  });
  vi.stubGlobal("ResizeObserver", class {
    readonly #callback: () => void;
    constructor(callback: () => void) { this.#callback = callback; }
    observe(target: Element) { callbacks.set(target, this.#callback); }
    disconnect() { callbacks.clear(); }
  });
  const view = render(<Layout navbar={<div>Editor</div>} canvas={<div>Model</div>} />);
  try {
    const root = view.container.querySelector<HTMLElement>('[data-slot="layout"]')!;
    const band = root.querySelector('[data-layout-band="start"]')!;
    const notify = callbacks.get(band)!;
    const read = () => root.style.getPropertyValue("--layout-clearance-top");
    expect(read()).toBe(`${clearance.initial}px`);
    height = clearance.intermediate;
    notify();
    height = clearance.latest;
    notify();
    expect(read()).toBe(`${clearance.initial}px`);
    expect(frame).toHaveBeenCalledTimes(1);
    const callback = frames.get(nextFrame)!;
    frames.delete(nextFrame);
    callback(0);
    expect(read()).toBe(`${clearance.latest}px`);
    notify();
    view.unmount();
    expect(cancel).toHaveBeenCalledWith(nextFrame);
    expect(frames.size).toBe(0);
    expect(read()).toBe("");
  } finally {
    view.unmount();
    vi.unstubAllGlobals();
    frame.mockRestore();
    cancel.mockRestore();
    measure.mockRestore();
  }
});
