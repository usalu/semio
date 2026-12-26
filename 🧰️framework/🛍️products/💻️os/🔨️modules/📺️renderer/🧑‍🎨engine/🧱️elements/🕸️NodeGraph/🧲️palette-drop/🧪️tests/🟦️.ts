/** 🧲️ A catalogue row lands on the graph it is released over.
 * @see ../🟦️.ts */
import { renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

const dragged = { current: null as { payload: string; types: string[] } | null };
vi.mock("@semio-tech/ui-react", () => ({ getActiveCataloguePointerDragData: () => dragged.current }));
const { useGraphPaletteDrop } = await import("../🟦️.ts");

afterEach(() => { dragged.current = null; });

const release = (over: Element | null, x: number, y: number): void => {
  document.elementFromPoint = () => over;
  window.dispatchEvent(new MouseEvent("pointerup", { clientX: x, clientY: y, bubbles: true }));
};

describe("🧲️ catalogue drops on a graph", () => {
  it("takes a row released over the graph, and only then", () => {
    const [canvas, layer, panel] = [document.createElement("div"), document.createElement("div"), document.createElement("div")];
    canvas.append(layer);
    const place = vi.fn();
    const view = renderHook(() => useGraphPaletteDrop({ current: canvas }, place));
    release(layer, 5, 6);
    expect(place).not.toHaveBeenCalled();
    dragged.current = { payload: '{"kind":"Base"}', types: [] };
    release(panel, 5, 6);
    expect(place).not.toHaveBeenCalled();
    release(layer, 5, 6);
    expect(place.mock.calls).toEqual([['{"kind":"Base"}', 5, 6]]);
    view.unmount();
    release(layer, 5, 6);
    expect(place).toHaveBeenCalledTimes(1);
  });
});
