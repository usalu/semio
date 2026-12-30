/** 📐️ A burst of navbar changes requires only one geometry pass per frame. */
import React from "react";
import { act, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { NavbarBandBody } from "../🟦️.tsx";
import fixture from "./geometry.json";
const panels = vi.hoisted(() => ({ boxes: [] as Array<{key:string;anchor:string;box:{left:number;right:number;top:number;bottom:number}}> }));
vi.mock("../../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx", async (original) => ({ ...(await original<object>()), useShellChromePanelBoxes: () => panels.boxes }));

afterEach(() => { panels.boxes = []; vi.unstubAllGlobals(); vi.restoreAllMocks(); });
it("keeps the first position and batches scroll, resize and membership changes", () => {
  let resize!: ResizeObserverCallback, mutation!: MutationCallback, frame!: FrameRequestCallback;
  const observed = new Set<Element>();
  vi.stubGlobal("ResizeObserver", class { constructor(cb: ResizeObserverCallback) { resize = cb; } observe(e: Element) { observed.add(e); } unobserve(e: Element) { observed.delete(e); } disconnect() { observed.clear(); } });
  vi.stubGlobal("MutationObserver", class { constructor(cb: MutationCallback) { mutation = cb; } observe() {} disconnect() {} });
  vi.stubGlobal("requestAnimationFrame", vi.fn((cb: FrameRequestCallback) => { frame = cb; return 1; }));
  vi.stubGlobal("cancelAnimationFrame", vi.fn());
  const rect = vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
    const width = this.getAttribute("data-slot") === "navbar-item" ? 60 : this.classList.contains("w-max") ? 100 : 400;
    return { x:0,y:0,left:0,top:0,right:width,bottom:40,width,height:40,toJSON:()=>({}) };
  });
  const view = render(<NavbarBandBody normalItems={[{ content: <span>Left</span> }]} centeredItems={[{ content: <span>Center</span>, centered: true }]} />);
  const row = view.container.querySelector('[data-shared-border-group]')!;
  const center = view.getByText("Center").parentElement!.parentElement!;
  expect(center.style.marginLeft).toBe("90px");
  expect(center.parentElement!.style.left).toBe("60px");
  const initial = rect.mock.calls.length;
  expect(initial).toBeGreaterThan(0);
  for (let i=0;i<fixture.burst;i++) { resize([], {} as ResizeObserver); mutation([], {} as MutationObserver); fireEvent.scroll(row); }
  expect(rect.mock.calls.length).toBe(initial);
  expect(requestAnimationFrame).toHaveBeenCalledTimes(1);
  act(() => frame(0));
  expect(rect.mock.calls.length).toBeGreaterThan(initial);
  expect(observed.has(row)).toBe(true);
  view.rerender(<NavbarBandBody normalItems={[{ content: <span>Left</span> }, { content: <span>New</span> }]} centeredItems={[{ content: <span>Center</span>, centered: true }]} />);
  const added = view.getByText("New").parentElement!;
  expect(observed.has(added)).toBe(false);
  act(() => frame(1));
  expect(observed.has(added)).toBe(true);
  const beforePanel = rect.mock.calls.length, requestsBeforePanel = vi.mocked(requestAnimationFrame).mock.calls.length;
  panels.boxes = [{ key:"panel:inspection", anchor:"top-right", box:{ left:300, right:400, top:0, bottom:40 } }];
  view.rerender(<NavbarBandBody normalItems={[{ content: <span>Left</span> }, { content: <span>New</span> }]} centeredItems={[{ content: <span>Center</span>, centered: true }]} />);
  expect(rect.mock.calls.length).toBe(beforePanel);
  expect(vi.mocked(requestAnimationFrame).mock.calls.length).toBe(requestsBeforePanel + 1);
  act(() => frame(2));
  expect(rect.mock.calls.length - beforePanel).toBe(initial + 1);
  expect(center.parentElement!.style.left).toBe("60px");
  expect(center.parentElement!.style.width).toBe("240px");
  expect(center.style.marginLeft).toBe("90px");
  view.unmount();
  expect(observed.size).toBe(0);
});
