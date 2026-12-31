/** 🧲️ A catalogue row lands on the graph it is released over.
 * @see ../🟦️.ts */
import { renderHook } from "@testing-library/react";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import { createElement } from "react";
import { render, fireEvent } from "@testing-library/react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider, Tree, CATALOGUE_DRAG_MIME, catalogueTreeDragController } from "@semio-tech/ui-react";
import { useGraphPaletteDrop } from "../🟦️.ts";
import cases from "./catalogue-owners.json" with { type: "json" };

const hitTest = document.elementFromPoint;
const originalPointerEvent = globalThis.PointerEvent;
beforeAll(() => {
  if (!globalThis.PointerEvent) globalThis.PointerEvent = class extends MouseEvent {
    readonly pointerId: number;
    constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerId = init.pointerId ?? 0; }
  } as unknown as typeof PointerEvent;
});
afterAll(() => { globalThis.PointerEvent = originalPointerEvent; });
afterEach(() => { document.elementFromPoint = hitTest; });

const release = (over: Element | null, x: number, y: number): void => {
  document.elementFromPoint = () => over;
  window.dispatchEvent(new PointerEvent("pointerup", { pointerId: 7, clientX: x, clientY: y, bubbles: true }));
};

describe("🧲️ catalogue drops on a graph", () => {
  it("takes a row released over the graph, and only then", () => {
    const [canvas, layer, panel] = [document.createElement("div"), document.createElement("div"), document.createElement("div")];
    canvas.append(layer);
    const place = vi.fn();
    const view = renderHook(() => useGraphPaletteDrop({ current: canvas }, place));
    release(layer, 5, 6);
    expect(place).not.toHaveBeenCalled();
    const source = catalogueTreeDragController().pointerPaletteDrag!;
    source.begin('{"kind":"Base"}', [CATALOGUE_DRAG_MIME], 7);
    release(panel, 5, 6);
    expect(place).not.toHaveBeenCalled();
    release(layer, 5, 6);
    expect(place.mock.calls).toEqual([['{"kind":"Base"}', 5, 6]]);
    view.unmount();
    release(layer, 5, 6);
    source.cancel();
    expect(place).toHaveBeenCalledTimes(1);
  });
});

it.each(cases)("$name", ({ target, pointer, drops }) => {
  const mount = (id: string) => {
    const scope = createShellScope({ shellId: id, storage: createMemoryStoragePort(), initialLocale: "en" });
    const canvas = document.createElement("div");
    const place = vi.fn();
    const Graph = () => {
      useGraphPaletteDrop({ current: canvas }, place);
      return null;
    };
    const source = createElement(Tree, {
      dragAndDropController: catalogueTreeDragController(),
      sections: [{ id, label: id, defaultOpen: true, items: [{ id, label: id + " row", dragData: { [CATALOGUE_DRAG_MIME]: id } }] }],
    });
    const view = render(createElement(ShellScopeProvider, { scope, children: createElement("div", { ref: scope.rootRef }, source, createElement(Graph)) }));
    return { canvas, place, view };
  };
  const left = mount("left");
  const right = mount("right");
  try {
    fireEvent.pointerDown(right.view.getByText("right row"), { button: 0, pointerId: 7, clientX: 2, clientY: 3 });
    fireEvent.pointerMove(window, { pointerId: 7, clientX: 40, clientY: 50 });
    document.elementFromPoint = () => target === "right" ? right.canvas : left.canvas;
    fireEvent.pointerUp(window, { pointerId: pointer, clientX: 40, clientY: 50 });
    expect([left.place.mock.calls.length, right.place.mock.calls.length]).toEqual(drops);
  } finally {
    right.view.unmount();
    left.view.unmount();
  }
});
