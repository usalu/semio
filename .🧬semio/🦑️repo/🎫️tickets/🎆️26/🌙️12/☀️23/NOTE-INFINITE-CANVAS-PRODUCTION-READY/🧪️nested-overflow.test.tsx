import { createElement, act } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, render } from "@semio-tech/ui-react/test";
const mock = vi.hoisted(() => {
  const instances: any[] = [];
  class Observer { observed = new Set<Element>(); constructor(public callback: (entries: any[]) => void) { instances.push(this); } observe(e: Element) { this.observed.add(e); } unobserve(e: Element) { this.observed.delete(e); } disconnect() { this.observed.clear(); } emit(...elements: Element[]) { this.callback(elements.filter(e => this.observed.has(e)).map(target => ({ target }))); } }
  vi.stubGlobal("ResizeObserver", Observer); return { instances };
});
import { useInkOverflow } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/📜️ink-scroll/🟦️.ts";
afterEach(() => cleanup());
function Inner({ enabled }: { enabled: boolean }) { const { ref, overflow } = useInkOverflow(enabled, "inner"); return createElement("div", { ref, "data-inner": "", "data-overflow": String(overflow) }, createElement("span")); }
function Nested({ outer, inner }: { outer: boolean; inner: boolean }) { const { ref, overflow } = useInkOverflow(outer, "outer"); return createElement("div", { ref, "data-outer": "", "data-overflow": String(overflow) }, createElement(Inner, { enabled: inner })); }
for (const removed of ["outer", "inner"] as const) it("preserves the " + (removed === "outer" ? "inner" : "outer") + " owner after removing " + removed, () => {
 let outerHeight = 20, innerHeight = 20;
 vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(40);
 vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockImplementation(function(this: HTMLElement) { return this.hasAttribute("data-outer") ? outerHeight : innerHeight; });
 const view = render(createElement(Nested, { outer: true, inner: true }));
 const outer = view.container.querySelector("[data-outer]")!, inner = view.container.querySelector("[data-inner]")!;
 const observer = mock.instances[0]; expect(observer.observed.has(inner)).toBe(true);
 view.rerender(createElement(Nested, { outer: removed !== "outer", inner: removed !== "inner" }));
 expect(observer.observed.has(inner)).toBe(true); outerHeight = 160; innerHeight = 160;
 act(() => observer.emit(outer, inner));
 expect((removed === "outer" ? inner : outer).getAttribute("data-overflow")).toBe("true");
 vi.restoreAllMocks();
});

it("measures each owner once when a batch names holder and child", () => {
  const counts = { outer: 0, inner: 0 };
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(40);
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockImplementation(function(this: HTMLElement) { if (this.hasAttribute("data-outer")) counts.outer++; if (this.hasAttribute("data-inner")) counts.inner++; return 100; });
  const view = render(createElement(Nested, { outer: true, inner: true }));
  const outer = view.container.querySelector("[data-outer]")!, inner = view.container.querySelector("[data-inner]")!, child = inner.firstElementChild!;
  counts.outer = 0; counts.inner = 0;
  act(() => mock.instances[0].emit(outer, inner, child));
  expect(counts).toEqual({ outer: 1, inner: 1 });
  vi.restoreAllMocks();
});
