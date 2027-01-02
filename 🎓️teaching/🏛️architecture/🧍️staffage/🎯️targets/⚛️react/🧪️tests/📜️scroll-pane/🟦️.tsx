/** 📜️ Scrollbar geometry and interaction in a pane. @see ./🥒️.feature */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { ScrollPane } from "../../🔨️modules/🪟️chrome/🟦️.tsx";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

it.each([
  { axis: "vertical", overflow: "overflowY", position: "scrollTop", scroll: "scrollHeight", gutterSize: "offsetWidth" },
  { axis: "horizontal", overflow: "overflowX", position: "scrollLeft", scroll: "scrollWidth", gutterSize: "offsetHeight" },
] as const)("shows an operable $axis scrollbar on an overlay-scrollbar host until its content fits", ({ axis, overflow, position, scroll, gutterSize }) => {
  let resize = () => {};
  vi.stubGlobal("ResizeObserver", class {
    constructor(measure: () => void) { resize = measure; }
    observe() {}
    disconnect() {}
  });
  render(<section data-staffage-scroll-parent=""><ScrollPane role="region" aria-label="Assets" className="overflow-auto"><p>Assets</p></ScrollPane></section>);
  const pane = screen.getByRole("region", { name: "Assets" });
  pane.style[overflow] = "auto";
  let extent = 600;
  let gutter = 0;
  Object.defineProperties(pane, { clientHeight: { value: 100 }, clientWidth: { value: 100 }, [gutterSize]: { get: () => 100 + gutter }, [scroll]: { get: () => extent } });
  act(resize);
  const scrollbar = screen.getByRole("scrollbar", { name: "Assets" });
  expect(scrollbar.getAttribute("aria-controls")).toBe(pane.id);
  expect(scrollbar.getAttribute("aria-orientation")).toBe(axis);
  expect(pane.tabIndex).toBe(0);
  const marker = new MutationObserver(() => undefined);
  marker.observe(pane, { attributes: true, attributeFilter: ["tabindex"] });
  act(resize);
  const changes = marker.takeRecords();
  marker.disconnect();
  expect(changes).toHaveLength(0);
  fireEvent.change(scrollbar, { target: { value: "250" } });
  expect(pane[position]).toBe(250);
  fireEvent.scroll(pane);
  expect(pane.hasAttribute("data-scroll-active")).toBe(true);
  gutter = 12;
  act(resize);
  expect(screen.queryByRole("scrollbar")).toBeNull();
  expect(pane.tabIndex).toBe(0);
  extent = 90;
  act(resize);
  expect(screen.queryByRole("scrollbar")).toBeNull();
  expect(pane.hasAttribute("data-scroll-active")).toBe(false);
});
