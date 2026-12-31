/** ↔️ A clipped strip offers a scroll control, and selected tabs stay visible. */
import * as React from "react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { act, cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { PanelTabBar, singleTreeLeaf } from "./🟦️.tsx";

const Stub = (): null => null;
const names = ["Run", "Media", "Results", "Export"];
const tabs = names.map((name, order) => singleTreeLeaf({ id: `tab-${order}`, icon: Stub, name, order, tree: { sections: [] } }));
const widths = (shown: number) => {
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(shown);
  vi.spyOn(HTMLElement.prototype, "scrollWidth", "get").mockReturnValue(400);
};

describe("↔️ the panel tab overflow controls", () => {
  beforeAll(() => {
    Element.prototype.scrollIntoView = () => undefined;
    globalThis.ResizeObserver ??= class { observe() {} disconnect() {} unobserve() {} };
  });
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("scrolls a clipped strip and opens the chosen tab", async () => {
    widths(100);
    const chosen: (readonly string[])[] = [];
    const view = render(<PanelTabBar variant="panel" tabs={tabs} activePath={[]} onActivePathChange={(path) => chosen.push(path)} />);
    const row = view.container.querySelector<HTMLElement>('[data-slot="panel-tabs"]')!;
    row.scrollBy = vi.fn();
    const forward = view.container.querySelector<HTMLButtonElement>('[data-slot="tab-row-arrow"][data-side="forward"]')!;
    expect(forward).toBeTruthy();
    await userEvent.setup().click(forward);
    expect(row.scrollBy).toHaveBeenCalledWith(expect.objectContaining({ left: 80 }));
    await userEvent.setup().click(view.getByRole("button", { name: "Export" }));
    expect(chosen).toEqual([["tab-3"]]);
  });

  it("reveals a selected tab without moving keyboard focus", () => {
    const view = render(<PanelTabBar variant="panel" tabs={tabs} activePath={[]} onActivePathChange={() => {}} />);
    const row = view.container.querySelector<HTMLElement>("[data-slot=panel-tabs]")!;
    const active = view.container.querySelector<HTMLElement>("[data-tab-id=tab-3]")!;
    Object.defineProperties(row, { clientWidth: { value: 100 }, clientHeight: { value: 40 }, scrollWidth: { value: 400 }, scrollHeight: { value: 40 } });
    row.style.overflowX = "auto";
    row.getBoundingClientRect = () => new DOMRect(0, 0, 100, 40);
    active.getBoundingClientRect = () => new DOMRect(250, 0, 50, 40);
    view.rerender(<PanelTabBar variant="panel" tabs={tabs} activePath={["tab-3"]} onActivePathChange={() => {}} />);
    expect(row.scrollLeft).toBe(200);
    expect(document.activeElement).not.toBe(active);
  });

  it("reveals the selected tab again when its row resizes", () => {
    const callbacks: ((entries: ResizeObserverEntry[]) => void)[] = [];
    vi.stubGlobal("ResizeObserver", class { constructor(callback: (entries: ResizeObserverEntry[]) => void) { callbacks.push(callback); } observe() {} disconnect() {} });
    const view = render(<PanelTabBar variant="panel" tabs={tabs} activePath={["tab-3"]} onActivePathChange={() => {}} />);
    const row = view.container.querySelector<HTMLElement>("[data-slot=panel-tabs]")!;
    const active = view.container.querySelector<HTMLElement>("[data-tab-id=tab-3]")!;
    Object.defineProperties(row, { clientWidth: { value: 100 }, clientHeight: { value: 40 }, scrollWidth: { value: 400 }, scrollHeight: { value: 40 } });
    row.style.overflowX = "auto";
    row.getBoundingClientRect = () => new DOMRect(0, 0, 100, 40);
    active.getBoundingClientRect = () => new DOMRect(250, 0, 50, 40);
    act(() => callbacks.forEach(callback => callback([])));
    expect(row.scrollLeft).toBe(200);
    expect(document.activeElement).not.toBe(active);
  });

  it("offers none where the strip fits", () => {
    widths(400);
    const view = render(<PanelTabBar variant="panel" tabs={tabs} activePath={[]} onActivePathChange={() => {}} />);
    expect(view.container.querySelector('[data-slot="tab-row-arrow"]')).toBeNull();
  });
});
