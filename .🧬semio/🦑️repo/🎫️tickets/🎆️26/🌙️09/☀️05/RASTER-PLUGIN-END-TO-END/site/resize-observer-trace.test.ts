import { expect, it, vi } from "vitest";
import { installResizeObserverTrace } from "./resize-observer-trace.ts";

it("keeps observer delivery and records its constructor, target and loop error", () => {
  let deliver!: ResizeObserverCallback;
  class Native {
    constructor(callback: ResizeObserverCallback) { deliver = callback; }
    observe() {} unobserve() {} disconnect() {}
  }
  window.ResizeObserver = Native as unknown as typeof ResizeObserver;
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  installResizeObserverTrace();
  const element = document.createElement("div"); element.id = "probe";
  const callback = vi.fn(() => element.style.setProperty("--window-quick-actions-width", "40px"));
  const observer = new ResizeObserver(callback);
  observer.observe(element);
  const rows = [{ target: element, contentRect: { width: 23, height: 7 } }] as ResizeObserverEntry[];
  deliver(rows, observer);
  expect(callback).toHaveBeenCalledWith(rows, observer);
  window.dispatchEvent(new ErrorEvent("error", { message: "ResizeObserver loop completed with undelivered notifications." }));
  expect(warn.mock.calls[0]?.[1]).toContain('"id":"probe"');
  expect(warn.mock.calls[0]?.[1]).toContain('"kind":"callback"');
  expect(warn.mock.calls[0]?.[1]).toContain("--window-quick-actions-width: 40px");
  warn.mockRestore();
});
