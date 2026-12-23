/** 🧪️ The React plot: one commit per drag, live preview, Escape, keys and names. */
import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import type { PlotPoint, PlotSpec } from "../../📐️geometry/🟦️.ts";
import { PointPlot } from "../../🟦️.tsx";

const spec = fixture.spec as unknown as PlotSpec;
const points = fixture.points as unknown as PlotPoint[];
const labels = { plot: "Curve", point: fixture.label.template, instructions: "Arrows move" };

function mount() {
  const calls = { drag: vi.fn(), commit: vi.fn(), cancel: vi.fn() };
  const view = render(<PointPlot id="plot" points={points} spec={spec} labels={labels} height={279} onDrag={calls.drag} onCommit={calls.commit} onCancel={calls.cancel} />);
  const area = view.container.querySelector<HTMLElement>('[data-slot="point-plot-area"]')!;
  const { x, y, width, height } = fixture.rect;
  area.getBoundingClientRect = () => ({ left: x, top: y, width, height, right: x + width, bottom: y + height }) as DOMRect;
  return { ...view, ...calls, area };
}

if (!window.PointerEvent)
  window.PointerEvent = class extends MouseEvent {
    readonly pointerId: number;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 0;
    }
  } as unknown as typeof PointerEvent;

afterEach(cleanup);

describe("PointPlot", () => {
  it("previews while dragging and commits one edit on release", () => {
    const view = mount();
    const [px, py] = fixture.projections[2]!.pixel;
    fireEvent.pointerDown(view.area, { pointerId: 1, button: 0, clientX: px, clientY: py });
    fireEvent.pointerMove(view.area, { pointerId: 1, clientX: px! + 10, clientY: py });
    fireEvent.pointerMove(view.area, { pointerId: 1, clientX: px! + 20, clientY: py });
    expect(view.drag).toHaveBeenCalledTimes(2);
    expect(view.commit).not.toHaveBeenCalled();
    fireEvent.pointerUp(view.area, { pointerId: 1 });
    expect(view.commit.mock.calls).toEqual([[[[0, 0], [84, 32], [192, 224], [255, 255]]]]);
  });

  it("follows every gesture of the fixture", () => {
    for (const gesture of fixture.gestures) {
      const view = mount();
      fireEvent.pointerDown(view.area, { pointerId: 1, button: 0, clientX: gesture.press[0], clientY: gesture.press[1] });
      if (gesture.drag) fireEvent.pointerMove(view.area, { pointerId: 1, clientX: gesture.drag[0], clientY: gesture.drag[1] });
      fireEvent.pointerUp(view.area, { pointerId: 1 });
      expect(view.commit.mock.calls, gesture.name).toEqual(gesture.release ? [[gesture.release]] : []);
      cleanup();
    }
  });

  it("drops an open drag on Escape and a plain click commits nothing", () => {
    const view = mount();
    const [px, py] = fixture.projections[2]!.pixel;
    fireEvent.pointerDown(view.area, { pointerId: 1, button: 0, clientX: px, clientY: py });
    fireEvent.pointerUp(view.area, { pointerId: 1 });
    fireEvent.pointerDown(view.area, { pointerId: 2, button: 0, clientX: px, clientY: py });
    fireEvent.pointerMove(view.area, { pointerId: 2, clientX: px! + 10, clientY: py });
    fireEvent.keyDown(view.getAllByRole("slider")[1]!, { key: "Escape" });
    fireEvent.pointerUp(view.area, { pointerId: 2 });
    expect(view.cancel).toHaveBeenCalledTimes(1);
    expect(view.commit).not.toHaveBeenCalled();
  });

  it("names every point and edits by key", () => {
    const view = mount();
    const handles = view.getAllByRole("slider");
    expect(handles[1]!.getAttribute("aria-label")).toBe(fixture.label.expected);
    fireEvent.keyDown(handles[1]!, { key: "ArrowUp", shiftKey: true });
    expect(view.commit).toHaveBeenLastCalledWith([[0, 0], [64, 42], [192, 224], [255, 255]]);
    fireEvent.keyDown(view.getAllByRole("slider")[2]!, { key: "Delete" });
    expect(view.commit).toHaveBeenLastCalledWith([[0, 0], [64, 42], [255, 255]]);
  });
});
