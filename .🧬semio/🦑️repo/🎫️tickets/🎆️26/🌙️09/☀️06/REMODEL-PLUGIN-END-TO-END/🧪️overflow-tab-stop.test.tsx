import { act, cleanup, render } from "@testing-library/react";
import React, { useRef } from "react";
import { afterEach, expect, test, vi } from "vitest";
import { useOverflowTabStop } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts";

let width = 100;
let height = 100;
const callbacks = new Set<ResizeObserverCallback>();
class Observer {
  constructor(private callback: ResizeObserverCallback) {}
  observe() { callbacks.add(this.callback); }
  disconnect() { callbacks.delete(this.callback); }
}
function View({ axis, tabIndex }: { axis: "horizontal" | "vertical" | "both"; tabIndex?: number }) {
  const ref = useRef<HTMLDivElement>(null);
  useOverflowTabStop(ref, axis, tabIndex);
  return <div ref={ref} tabIndex={tabIndex}><span>content</span></div>;
}
afterEach(() => { cleanup(); vi.unstubAllGlobals(); vi.restoreAllMocks(); callbacks.clear(); width = height = 100; });
test("only automatic overflow becomes a tab stop, preserving explicit ownership", () => {
  vi.stubGlobal("ResizeObserver", Observer);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(100);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(100);
  vi.spyOn(HTMLElement.prototype, "scrollWidth", "get").mockImplementation(() => width);
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockImplementation(() => height);
  const { container, rerender } = render(<View axis="vertical" />);
  const view = container.firstElementChild!;
  expect(view.hasAttribute("tabindex")).toBe(false);
  width = 200;
  act(() => callbacks.forEach(callback => callback([], {} as ResizeObserver)));
  expect(view.hasAttribute("tabindex")).toBe(false);
  height = 200;
  act(() => callbacks.forEach(callback => callback([], {} as ResizeObserver)));
  expect(view.getAttribute("tabindex")).toBe("0");
  rerender(<View axis="vertical" tabIndex={0} />);
  expect(view.getAttribute("tabindex")).toBe("0");
  rerender(<View axis="vertical" tabIndex={-1} />);
  expect(view.getAttribute("tabindex")).toBe("-1");
  rerender(<View axis="horizontal" />);
  expect(view.getAttribute("tabindex")).toBe("0");
  width = 100;
  act(() => callbacks.forEach(callback => callback([], {} as ResizeObserver)));
  expect(view.hasAttribute("tabindex")).toBe(false);
});
